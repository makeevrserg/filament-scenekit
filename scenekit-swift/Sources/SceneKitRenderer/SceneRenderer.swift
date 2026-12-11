import Foundation
import SceneKitCore
import SceneKitFilament
import SwiftProtobuf

private let matrixSize = 16
private let maxInstanceRows = 16384
private let defaultAperture: Float = 16
private let defaultShutter: Float = 1 / 125
private let defaultIso: Float = 100

private struct Drawable {
    let part: GeometryPart
    let materialId: String
    let instance: OpaquePointer
}

private final class MeshNode {
    let node: Int
    let entity: UInt32
    var inScene = false

    init(node: Int, entity: UInt32) {
        self.node = node
        self.entity = entity
    }
}

private final class LightNode {
    let node: Int
    let entity: UInt32
    let light: Sceneapi_V1_LightDesc
    var intensity: Float
    var inScene = false
    var innerCone: Float
    var outerCone: Float

    init(node: Int, entity: UInt32, light: Sceneapi_V1_LightDesc, intensity: Float) {
        self.node = node
        self.entity = entity
        self.light = light
        self.intensity = intensity
        innerCone = light.innerCone
        outerCone = light.outerCone
    }
}

private enum LightField {
    case intensity, innerCone, outerCone
}

private final class LightTarget {
    let nodes: [LightNode]
    var intensity: Float?
    var inner: Float?
    var outer: Float?

    init(nodes: [LightNode]) {
        self.nodes = nodes
    }

    func update(_ field: LightField, _ value: Float) {
        switch field {
        case .intensity: intensity = value
        case .innerCone: inner = value
        case .outerCone: outer = value
        }
    }
}

private enum PropertyRoute {
    case ignored
    case saturation
    case cameraFov
    case materialOverride(MaterialUniform)
    case light(LightTarget, LightField)
}

private final class ModuleChunk {
    let entity: UInt32
    let rows: Int
    let texture: OpaquePointer
    let drawables: [Drawable]
    var inScene = false
    var basis: [UInt64]?
    var basisRetryIn = 0

    init(entity: UInt32, rows: Int, texture: OpaquePointer, drawables: [Drawable]) {
        self.entity = entity
        self.rows = rows
        self.texture = texture
        self.drawables = drawables
    }
}

private final class ModuleInstances {
    let count: Int
    let datablock: UInt32?
    let motionWidth: Int
    var chunks: [ModuleChunk]?
    var revision: UInt64?
    var tableRevision: UInt64?
    var isCollapsed = false

    init(count: Int, datablock: UInt32?, motionWidth: Int) {
        self.count = count
        self.datablock = datablock
        self.motionWidth = motionWidth
    }
}

private final class DeformedNode {
    let node: Int
    let uid: String
    let parts: [GeometryPart]
    var revision: UInt64?

    init(node: Int, uid: String, parts: [GeometryPart]) {
        self.node = node
        self.uid = uid
        self.parts = parts
    }
}

enum SceneLoadError: Error, CustomStringConvertible {
    case manifestMissing(URL)

    var description: String {
        switch self {
        case let .manifestMissing(url): "no manifest.json or packed/manifest.json in \(url.path)"
        }
    }
}

final class SceneRenderer {
    private let stage: SceneStage
    private let engine: OpaquePointer
    private let folder: SceneFolder
    private let core: SkCore
    private let description: Sceneapi_V1_SceneDescription
    private let cameraNode: Int
    private let activeCamera: Sceneapi_V1_CameraDesc?
    private var data = UnsafeRawBufferPointer(start: nil, count: 0)
    private var seenRevision: UInt64 = 0
    private var isFullApplyPending = true
    private var frame = Sceneapi_V1_Frame()
    private let castsShadows: Bool
    private var look: SceneLook!
    private var materials: MaterialLibrary!
    private var geometry: GeometryFactory!
    private var geometryByDatablock: [String: DatablockGeometry?] = [:]
    private var deformedNodeIndexes: Set<Int> = []
    private var deformedNodes: [DeformedNode] = []
    private var meshNodes: [MeshNode] = []
    private var lightNodes: [LightNode] = []
    private var moduleSlots: [[ModuleInstances?]] = []
    private var pendingMeshes: [Int: Sceneapi_V1_NodeDesc] = [:]
    private enum Deferred {
        case mesh(Int), lsystem(GeneratedMesh), module(Int, Int)
    }
    private var deferred: [Deferred] = []
    private var pendingLsystems: Set<Int> = []
    private var generatedMeshes: [GeneratedMesh] = []
    private var routes: [PropertyRoute] = []
    private var lightTargets: [String: LightTarget] = [:]
    private var lightUpdates: [LightTarget] = []
    private let chunkRows: Int
    private var matrix = [Float](repeating: 0, count: matrixSize)
    private var motionUniforms: [Float] = []
    private var visible = Data()
    private var nodeChanged: [Bool]
    let bindingSpecs: [BindingSpec]

    init(stage: SceneStage, folder: SceneFolder) throws {
        self.stage = stage
        engine = stage.engine
        self.folder = folder
        let packed = folder.data("packed/manifest.json")
        guard let manifest = packed ?? folder.data("manifest.json") else { throw SceneLoadError.manifestMissing(folder.url) }
        core = try SkCore.loadBytes(manifestJson: manifest, moduleColors: false)
        description = try Sceneapi_V1_SceneDescription(serializedBytes: core.description())
        let described = description
        let cameraNode = described.hasCameraNode ? Int(described.cameraNode) : -1
        self.cameraNode = cameraNode
        let cameraIndex = described.nodes[safe: cameraNode].flatMap { $0.hasCamera ? Int($0.camera) : nil } ?? -1
        activeCamera = described.cameras[safe: cameraIndex]
        nodeChanged = [Bool](repeating: false, count: described.nodes.count)
        chunkRows = min(maxInstanceRows, stage.runtime.maxTextureSize)
        bindingSpecs = described.bindings.compactMap(Self.bindingSpec)
        let lights = described.nodes.compactMap { node in node.hasLight ? described.lights[safe: Int(node.light)] : nil }
        castsShadows = lights.contains { $0.castShadows }
        frame = try decode(core.frame())
        look = SceneLook(stage: stage.stage, view: description.hasView ? description.view : nil,
                         environment: description.hasEnvironment ? description.environment : nil, castsShadows: castsShadows, folder: folder)
        materials = MaterialLibrary(runtime: stage.runtime, folder: folder, paramsRoot: packed != nil ? "packed/materials" : "materials",
                                    description: description, compileVariants: selectCompileVariants(sceneLights: lights))
        try enableMotion()
        geometry = GeometryFactory(engine: engine, folder: folder)
        deformedNodeIndexes = Set(frame.deformers.map { Int($0.node) })
        generatedMeshes = frame.lsystems.enumerated().compactMap { slot, info in
            guard info.hasLsystem, info.hasNode, let recipe = description.lsystems[safe: Int(info.lsystem)] else { return nil }
            return GeneratedMesh(engine: engine, stage: stage.stage, materials: materials, receivesShadows: castsShadows,
                                 id: recipe.id, node: Int(info.node), slot: slot)
        }
        build()
    }

    private func build() {
        _ = readVisibility()
        prepareFirstFrameMaterials()
        skf_engine_flush(engine)
        for (index, node) in description.nodes.enumerated() {
            switch node.kind {
            case .mesh: if isVisible(index) { buildMeshNode(index, node) } else { deferMeshNode(index, node) }
            case .light: buildLightNode(index, node)
            default: break
            }
        }
        for mesh in generatedMeshes where !isVisible(mesh.node) { pendingLsystems.insert(mesh.slot) }
        routes = description.propertyPointers.map(buildRoute)
        lightUpdates = Array(lightTargets.values)
        applyAperture(activeCamera?.aperture ?? defaultAperture)
        if let lens = activeCamera { stage.setLens(yfov: lens.yfov, near: lens.near, far: lens.far) }
        applyFrame()
        deferred = pendingMeshes.keys.sorted().map(Deferred.mesh)
        for mesh in generatedMeshes where pendingLsystems.contains(mesh.slot) { deferred.append(.lsystem(mesh)) }
        for (generator, slots) in moduleSlots.enumerated() {
            for (slot, module) in slots.enumerated() where module != nil && module?.chunks == nil {
                deferred.append(.module(generator, slot))
            }
        }
        deferred.reverse()
        if deferred.isEmpty { geometry.finishPreparing() }
    }

    func buildDeferred() {
        guard !deferred.isEmpty else { return }
        let deadline = DispatchTime.now().uptimeNanoseconds + 2_000_000
        repeat {
            switch deferred.removeLast() {
            case let .mesh(index):
                if let node = pendingMeshes.removeValue(forKey: index) { buildMeshNode(index, node) }
            case let .lsystem(mesh):
                if pendingLsystems.remove(mesh.slot) != nil { applyGeneratedMesh(mesh, true) }
            case let .module(index, slot):
                if let generator = frame.generators[safe: index], generator.hasNode,
                   let slots = moduleSlots[safe: index], let module = slots[safe: slot] ?? nil, module.chunks == nil {
                    _ = buildModuleChunks(module, node: Int(generator.node))
                }
            }
        } while !deferred.isEmpty && DispatchTime.now().uptimeNanoseconds < deadline
        if deferred.isEmpty { geometry.finishPreparing() }
    }

    func setBinding(_ name: String, _ value: BindingValue) {
        var command = Sceneapi_V1_Command()
        switch value {
        case let .bool(flag): command.setBool = .with { $0.id = name; $0.value = flag }
        case let .number(number): command.setNumber = .with { $0.id = name; $0.value = number }
        case let .text(text): command.setText = .with { $0.id = name; $0.value = text }
        }
        send(command, what: "binding \(name)")
    }

    func fire(_ name: String) {
        var command = Sceneapi_V1_Command()
        command.fire = .with { $0.id = name }
        send(command, what: "trigger \(name)")
    }

    func restart() {
        var command = Sceneapi_V1_Command()
        command.reset = Sceneapi_V1_Reset()
        send(command, what: "reset")
        guard let decoded = try? decode(core.frame()) else { return }
        frame = decoded
        generatedMeshes.forEach { $0.invalidate() }
        applyFrame()
    }

    func step(_ dt: Float) {
        let view = core.tick(dtSeconds: dt)
        if !view.changed && view.revision == seenRevision + 1 {
            data = UnsafeRawBufferPointer(start: UnsafeRawPointer(bitPattern: UInt(view.dataAddress)), count: Int(view.dataLength))
            seenRevision = view.revision
            return
        }
        guard let decoded = try? decode(view) else { return }
        frame = decoded
        applyFrame()
    }

    private func send(_ command: Sceneapi_V1_Command, what: String) {
        do {
            let bytes: Data = try command.serializedBytes()
            try core.command(command: bytes)
        } catch {
            print("\(what) refused: \(error)")
        }
    }

    private func decode(_ view: FrameView) throws -> Sceneapi_V1_Frame {
        if view.revision != seenRevision + 1 { isFullApplyPending = true }
        seenRevision = view.revision
        data = UnsafeRawBufferPointer(start: UnsafeRawPointer(bitPattern: UInt(view.dataAddress)), count: Int(view.dataLength))
        guard let message = UnsafeMutableRawPointer(bitPattern: UInt(view.messageAddress)) else { return Sceneapi_V1_Frame() }
        let bytes = Data(bytesNoCopy: message, count: Int(view.messageLength), deallocator: .none)
        return try Sceneapi_V1_Frame(serializedBytes: bytes)
    }

    private func span(_ span: Sceneapi_V1_Span) -> UnsafeRawBufferPointer {
        guard let base = data.baseAddress, Int(span.offset) + Int(span.length) <= data.count else { return UnsafeRawBufferPointer(start: nil, count: 0) }
        return UnsafeRawBufferPointer(start: base.advanced(by: Int(span.offset)), count: Int(span.length))
    }

    private static func bindingSpec(_ binding: Sceneapi_V1_BindingDesc) -> BindingSpec? {
        switch binding.kind {
        case let .number(spec)?: .number(name: binding.name, initial: spec.initial, min: spec.min, max: spec.max)
        case let .flag(spec)?: .bool(name: binding.name, initial: spec.initial)
        case .trigger?: .trigger(name: binding.name)
        case let .choice(spec)?: .choice(name: binding.name, initial: spec.initial, options: spec.options)
        case nil: nil
        }
    }

    private func applyProperties() {
        for property in frame.properties {
            guard Int(property.index) < routes.count else { continue }
            switch routes[Int(property.index)] {
            case .ignored: break
            case .saturation: if let value = firstComponent(property) { look.setSaturation(value) }
            case .cameraFov: if let value = firstComponent(property), let lens = activeCamera { stage.setLens(yfov: value, near: lens.near, far: lens.far) }
            case let .light(target, field): if let value = firstComponent(property) { target.update(field, value) }
            case let .materialOverride(uniform): applyMaterialOverride(uniform, property)
            }
        }
        lightUpdates.forEach(applyLightUpdate)
    }

    private func buildRoute(_ pointer: String) -> PropertyRoute {
        let parts = pointer.split(separator: "/").map(String.init)
        guard let kind = parts.first else { return .ignored }
        if kind == "render_settings" {
            return parts.dropFirst().joined(separator: "/") == "tone_mapping/saturation" ? .saturation : .ignored
        }
        guard parts.count > 1 else { return .ignored }
        let id = parts[1]
        let path = parts.dropFirst(2).joined(separator: "/")
        switch kind {
        case "materialOverrides": return materials.findUniform(id, path: path).map { .materialOverride($0) } ?? .ignored
        case "lights": return buildLightRoute(id, path)
        case "cameras": return path == "yfov" && id == activeCamera?.id ? .cameraFov : .ignored
        default: return .ignored
        }
    }

    private func buildLightRoute(_ id: String, _ path: String) -> PropertyRoute {
        let field: LightField
        switch path {
        case "intensity": field = .intensity
        case "innerConeAngle": field = .innerCone
        case "outerConeAngle": field = .outerCone
        default: return .ignored
        }
        let target = lightTargets[id] ?? LightTarget(nodes: lightNodes.filter { $0.light.id == id })
        lightTargets[id] = target
        return .light(target, field)
    }

    private func firstComponent(_ property: Sceneapi_V1_Property) -> Float? {
        switch property.value {
        case let .number(number)?: Float(number)
        case let .flag(flag)?: flag ? 1 : 0
        case let .vector(vector)?: vector.components.first.map(Float.init)
        default: nil
        }
    }

    private func applyMaterialOverride(_ uniform: MaterialUniform, _ property: Sceneapi_V1_Property) {
        switch property.value {
        case let .number(number)?: materials.setUniform(uniform, [Float(number)])
        case let .flag(flag)?: materials.setUniform(uniform, [flag ? 1 : 0])
        case let .vector(vector)? where !vector.components.isEmpty: materials.setUniform(uniform, vector.components.map(Float.init))
        default: break
        }
    }

    private func applyLightUpdate(_ target: LightTarget) {
        guard target.intensity != nil || target.inner != nil || target.outer != nil else { return }
        for node in target.nodes {
            if let value = target.intensity, value != node.intensity {
                node.intensity = value
                setIntensity(node.entity, lightType(node.light), value)
            }
            let inner = target.inner ?? node.innerCone
            let outer = target.outer ?? node.outerCone
            if (target.inner != nil || target.outer != nil) && (inner != node.innerCone || outer != node.outerCone) {
                node.innerCone = inner
                node.outerCone = outer
                skf_light_set_spot_cone(engine, node.entity, inner, outer)
            }
        }
        target.intensity = nil
        target.inner = nil
        target.outer = nil
    }

    private func setIntensity(_ entity: UInt32, _ type: SKFLightType, _ value: Float) {
        switch type {
        case SKFLightDirectional: skf_light_set_intensity(engine, entity, value)
        case SKFLightSpot: skf_light_set_intensity_candela(engine, entity, value / (4 * .pi))
        default: skf_light_set_intensity_candela(engine, entity, value)
        }
    }

    private func applyDeformers() {
        for state in frame.deformers {
            guard let node = deformedNodes.first(where: { $0.node == Int(state.node) }) else { continue }
            applyDeformer(state.revision, node)
        }
    }

    private func applyDeformer(_ revision: UInt64, _ node: DeformedNode) {
        guard revision != node.revision else { return }
        node.revision = revision
        for part in node.parts {
            let bent = core.deformMesh(nodeUid: node.uid, positions: part.data.positions.bytes, normals: (part.data.normals ?? []).bytes)
            let normals = bent.normals.floats()
            geometry.reshape(part, positions: bent.positions.floats(), normals: normals.isEmpty ? nil : normals)
        }
    }

    private func geometryFor(_ block: Sceneapi_V1_DatablockDesc) -> DatablockGeometry? {
        if let cached = geometryByDatablock[block.uid] { return cached }
        let built = geometry.build(block)
        geometryByDatablock[block.uid] = built
        return built
    }

    private func datablock(_ node: Sceneapi_V1_NodeDesc) -> Sceneapi_V1_DatablockDesc? {
        node.hasDatablock ? description.datablocks[safe: Int(node.datablock)] : nil
    }

    private func datablock(_ module: Sceneapi_V1_ModuleFrame) -> Sceneapi_V1_DatablockDesc? {
        module.hasDatablock ? description.datablocks[safe: Int(module.datablock)] : nil
    }

    private func buildMeshNode(_ index: Int, _ node: Sceneapi_V1_NodeDesc) {
        guard !node.clonerSource, let block = datablock(node) else { return }
        let built: DatablockGeometry?
        if deformedNodeIndexes.contains(index) {
            built = geometry.build(block)
            if let built { deformedNodes.append(DeformedNode(node: index, uid: node.uid, parts: built.parts)) }
        } else {
            built = geometryFor(block)
        }
        guard let geo = built else { return }
        let kind: MeshKind = geo.procedural ? .generated : .imported
        let drawables = geo.parts.compactMap { part -> Drawable? in
            guard let id = part.materialId, let instance = materials.shared(id, kind: kind) else { return nil }
            return Drawable(part: part, materialId: id, instance: instance)
        }
        if drawables.isEmpty {
            print("mesh node \(node.name) has no drawable material")
            return
        }
        let entity = renderable(drawables, instances: 0)
        setWorld(entity, index)
        meshNodes.append(MeshNode(node: index, entity: entity))
        if let state = frame.deformers.first(where: { Int($0.node) == index }), let deformed = deformedNodes.first(where: { $0.node == index }) {
            applyDeformer(state.revision, deformed)
        }
    }

    private func deferMeshNode(_ index: Int, _ node: Sceneapi_V1_NodeDesc) {
        guard isDrawnMesh(node), datablock(node) != nil else { return }
        pendingMeshes[index] = node
    }

    private func buildVisiblePendingMeshes() {
        for index in pendingMeshes.keys.sorted() where isVisible(index) {
            if let node = pendingMeshes.removeValue(forKey: index) { buildMeshNode(index, node) }
        }
    }

    private func prepareFirstFrameMaterials() {
        for (index, node) in description.nodes.enumerated() {
            guard let block = datablock(node), isDrawnMesh(node), isVisible(index) else { continue }
            let kind: MeshKind = block.hasProcedural ? .generated : .imported
            materialIds(block).forEach { materials.prepare($0, kind: kind, priority: SKFCompileHigh) }
        }
        for generator in frame.generators {
            let isShown = generator.hasNode && isVisible(Int(generator.node))
            for module in generator.modules {
                guard isShown, module.count > 0, let block = datablock(module) else { continue }
                materialIds(block).forEach { materials.prepare($0, kind: moduleKind(module), priority: SKFCompileHigh) }
            }
        }
        for lsystem in frame.lsystems {
            guard lsystem.hasLsystem, lsystem.hasNode, isVisible(Int(lsystem.node)), let recipe = description.lsystems[safe: Int(lsystem.lsystem)] else { continue }
            if recipe.hasTrunkMaterial {
                materials.prepare(recipe.trunkMaterial, kind: materials.hasFlow(recipe.trunkMaterial) ? .flow : .generated, priority: SKFCompileHigh)
            }
            recipe.penMaterials.forEach { materials.prepare($0, kind: .generated, priority: SKFCompileHigh) }
        }
    }

    private func isDrawnMesh(_ node: Sceneapi_V1_NodeDesc) -> Bool {
        node.kind == .mesh && !node.clonerSource
    }

    private func materialIds(_ block: Sceneapi_V1_DatablockDesc) -> [String] {
        if block.hasProcedural { return block.procedural.hasMaterial ? [block.procedural.material] : [] }
        return block.primitives.primitives.compactMap { $0.hasMaterial ? $0.material : nil }
    }

    private func selectCompileVariants(sceneLights: [Sceneapi_V1_LightDesc]) -> CompileVariants {
        let flags = skf_stage_view_flags(stage.stage)
        let firstVisible = frame.nodeVisible
        let firstLights = description.nodes.enumerated().compactMap { index, node -> Sceneapi_V1_LightDesc? in
            guard index < firstVisible.count, firstVisible[firstVisible.startIndex + index] != 0, node.hasLight else { return nil }
            return description.lights[safe: Int(node.light)]
        }
        let lighting = lightingVariants(sceneLights)
        let receivesShadows = flags.shadowing && castsShadows
        var scene = lighting
        if receivesShadows { scene |= UInt32(SKFVariantShadowReceiver) }
        if receivesShadows && flags.vsm { scene |= UInt32(SKFVariantVsm) }
        if flags.fog { scene |= UInt32(SKFVariantFog) }
        if flags.ssr { scene |= UInt32(SKFVariantSsr) }
        let hasDepthPass = receivesShadows || flags.ambientOcclusion || flags.temporalAntiAliasing
        let firstLighting = lightingVariants(firstLights)
        let laterLighting = lighting & ~firstLighting
        let fog = flags.fog ? UInt32(SKFVariantFog) : 0
        let depthVariants = UInt32(SKFVariantVsm) | UInt32(SKFVariantSsr)
        return CompileVariants(
            scene: scene,
            firstFrame: scene & ~laterLighting,
            firstFrameConstants: firstLighting | fog,
            firstFrameDepth: hasDepthPass || flags.ssr ? scene & depthVariants : nil
        )
    }

    private func lightingVariants(_ lights: [Sceneapi_V1_LightDesc]) -> UInt32 {
        let directional = lights.filter { $0.lightType == .directional }.count
        var variants: UInt32 = 0
        if directional > 0 { variants |= UInt32(SKFVariantDirectionalLighting) }
        if lights.count > directional { variants |= UInt32(SKFVariantDynamicLighting) }
        return variants
    }

    private func lightType(_ light: Sceneapi_V1_LightDesc) -> SKFLightType {
        switch light.lightType {
        case .point: SKFLightPoint
        case .spot: SKFLightSpot
        default: SKFLightDirectional
        }
    }

    private func buildLightNode(_ index: Int, _ node: Sceneapi_V1_NodeDesc) {
        guard node.hasLight, let light = description.lights[safe: Int(node.light)] else { return }
        let type = lightType(light)
        let entity = skf_entity_create(engine, true)
        skf_light_create(engine, entity, type, light.castShadows)
        let color = light.hasColor ? light.color : Sceneapi_V1_Rgb.with { $0.r = 1; $0.g = 1; $0.b = 1 }
        skf_light_set_color(engine, entity, color.r, color.g, color.b)
        if type == SKFLightSpot { skf_light_set_spot_cone(engine, entity, light.innerCone, light.outerCone) }
        setIntensity(entity, type, light.intensity)
        if light.range > 0 { skf_light_set_falloff(engine, entity, light.range) }
        lightNodes.append(LightNode(node: index, entity: entity, light: light, intensity: light.intensity))
    }

    private func renderable(_ drawables: [Drawable], instances: Int) -> UInt32 {
        let entity = skf_entity_create(engine, true)
        let shadows = castsShadows && !drawables.contains { materials.blending($0.materialId) == "add" }
        let builder = skf_renderable_begin(drawables.count)
        for (index, drawable) in drawables.enumerated() {
            skf_renderable_geometry(builder, index, drawable.part.vertices, drawable.part.indices, 0, drawable.part.data.indices.count)
            skf_renderable_material(builder, index, drawable.instance)
        }
        skf_renderable_build(builder, engine, entity, drawables[0].part.box, shadows, shadows, UInt16(instances))
        return entity
    }

    private func buildModuleChunks(_ module: ModuleInstances, node: Int) -> [ModuleChunk] {
        let chunks = buildChunks(datablock: module.datablock, count: module.count, motionWidth: module.motionWidth)
        if chunks.isEmpty { print("generator module datablock=\(String(describing: module.datablock)) count=\(module.count) has nothing to draw") }
        module.chunks = chunks
        module.tableRevision = nil
        chunks.forEach { setWorld($0.entity, node) }
        return chunks
    }

    private func buildChunks(datablock: UInt32?, count: Int, motionWidth: Int) -> [ModuleChunk] {
        let kind: MeshKind = motionWidth > 0 ? .motion : .instanced
        guard let datablock, let block = description.datablocks[safe: Int(datablock)], let geo = geometryFor(block) else { return [] }
        return stride(from: 0, to: count, by: chunkRows).compactMap { start in
            let rows = min(chunkRows, count - start)
            let texture = materials.createInstanceTexture(rows: rows, columns: motionWidth > 0 ? motionWidth : MaterialLibrary.instanceColumns)
            let drawables = geo.parts.compactMap { part -> Drawable? in
                guard let id = part.materialId, let instance = materials.instantiate(id, kind: kind, instanceTransforms: texture) else { return nil }
                return Drawable(part: part, materialId: id, instance: instance)
            }
            if drawables.isEmpty {
                materials.releaseTexture(texture)
                return nil
            }
            return ModuleChunk(entity: renderable(drawables, instances: rows), rows: rows, texture: texture, drawables: drawables)
        }
    }

    private func destroyModule(_ module: ModuleInstances) {
        for chunk in module.chunks ?? [] {
            skf_stage_remove(stage.stage, chunk.entity)
            skf_entity_destroy(engine, chunk.entity)
            chunk.drawables.forEach { materials.release($0.materialId, instance: $0.instance) }
            materials.releaseTexture(chunk.texture)
        }
    }

    private func applyFrame() {
        let isFull = isFullApplyPending
        isFullApplyPending = false
        applyProperties()
        applyDeformers()
        markChangedNodes(isFull)
        let isVisibilityPass = readVisibility() || isFull
        if isVisibilityPass { buildVisiblePendingMeshes() }
        for mesh in meshNodes {
            if nodeChanged[mesh.node] { setWorld(mesh.entity, mesh.node) }
            if isVisibilityPass { mesh.inScene = toggle(mesh.entity, mesh.inScene, isVisible(mesh.node)) }
        }
        for light in lightNodes {
            if nodeChanged[light.node] { setWorld(light.entity, light.node) }
            if isVisibilityPass { light.inScene = toggle(light.entity, light.inScene, isVisible(light.node)) }
        }
        if cameraNode >= 0, cameraNode < nodeChanged.count, nodeChanged[cameraNode], readWorld(cameraNode) {
            skf_stage_set_camera_model(stage.stage, matrix)
        }
        applyGenerators(isVisibilityPass)
        for mesh in generatedMeshes {
            guard isVisible(mesh.node) else {
                mesh.hide()
                continue
            }
            let wasPending = pendingLsystems.remove(mesh.slot) != nil
            applyGeneratedMesh(mesh, isVisibilityPass || wasPending)
        }
        stage.isStale = true
    }

    private func markChangedNodes(_ isFull: Bool) {
        for index in nodeChanged.indices { nodeChanged[index] = isFull }
        for node in frame.changedNodes where Int(node) < nodeChanged.count { nodeChanged[Int(node)] = true }
    }

    private func applyGenerators(_ isVisibilityPass: Bool) {
        for (index, generator) in frame.generators.enumerated() {
            if index == moduleSlots.count { moduleSlots.append([]) }
            for (slot, module) in generator.modules.enumerated() {
                if slot == moduleSlots[index].count { moduleSlots[index].append(nil) }
                moduleSlots[index][slot] = updateModule(generator, module, moduleSlots[index][slot], isVisibilityPass)
            }
            while moduleSlots[index].count > generator.modules.count {
                if let module = moduleSlots[index].removeLast() { destroyModule(module) }
            }
        }
        while moduleSlots.count > frame.generators.count {
            moduleSlots.removeLast().compactMap { $0 }.forEach(destroyModule)
        }
    }

    private func applyGeneratedMesh(_ mesh: GeneratedMesh, _ isVisibilityPass: Bool) {
        let state = frame.lsystems[safe: mesh.slot]
        let isReshaped = (state?.epoch ?? 0) != mesh.epoch
        if isReshaped, let view = core.lsystemGeometry(id: mesh.id) { mesh.update(view) }
        mesh.pulses(state?.hasPulses == true ? state?.pulses : nil, revision: state?.pulsesRevision ?? 0, data: data)
        let isPlaced = isReshaped || isVisibilityPass || (mesh.node < nodeChanged.count && nodeChanged[mesh.node])
        if isPlaced, readWorld(mesh.node) { mesh.place(matrix, show: isVisible(mesh.node)) }
    }

    private func updateModule(_ generator: Sceneapi_V1_GeneratorFrame, _ module: Sceneapi_V1_ModuleFrame, _ existing: ModuleInstances?, _ isVisibilityPass: Bool) -> ModuleInstances? {
        let count = Int(module.count)
        let datablock: UInt32? = module.hasDatablock ? module.datablock : nil
        let motionWidth = module.hasMotion ? Int(module.motion.width) : 0
        let reused = existing.flatMap { $0.count == count && $0.datablock == datablock && $0.motionWidth == motionWidth ? $0 : nil }
        if reused == nil, let existing { destroyModule(existing) }
        guard count > 0, generator.hasNode else { return nil }
        let node = Int(generator.node)
        let target = reused ?? ModuleInstances(count: count, datablock: datablock, motionWidth: motionWidth)
        let isNew = reused == nil
        let isMoved = isNew || (node < nodeChanged.count && nodeChanged[node])
        let wasCollapsed = target.isCollapsed
        if isMoved { target.isCollapsed = isCollapsed(node) }
        let isToggled = isNew || isVisibilityPass || wasCollapsed != target.isCollapsed
        let show = isVisible(node) && !target.isCollapsed
        let isBuilt = target.chunks != nil
        let chunks = target.chunks ?? (show ? buildModuleChunks(target, node: node) : [])
        if show && target.revision != module.revision {
            if module.hasMotion { uploadMotion(target, module.motion) } else { uploadModule(target, module.hasTransforms ? module.transforms : nil) }
            target.revision = module.revision
        }
        for chunk in chunks {
            if isMoved && isBuilt { setWorld(chunk.entity, node) }
            if isToggled { chunk.inScene = toggle(chunk.entity, chunk.inScene, show) }
        }
        return target
    }

    private func moduleKind(_ module: Sceneapi_V1_ModuleFrame) -> MeshKind { module.hasMotion ? .motion : .instanced }

    private func enableMotion() throws {
        let datablocks = description.datablocks.indices.filter { index in
            let ids = materialIds(description.datablocks[index])
            return !ids.isEmpty && ids.allSatisfy(materials.hasMotion)
        }
        guard !datablocks.isEmpty else { return }
        var command = Sceneapi_V1_Command()
        command.setMotion = .with { $0.datablocks = datablocks.map(UInt32.init) }
        send(command, what: "motion")
        frame = try decode(core.frame())
    }

    private func uploadMotion(_ module: ModuleInstances, _ motion: Sceneapi_V1_MotionFrame) {
        if motion.hasTable, module.tableRevision != motion.tableRevision {
            uploadMotionTable(module, motion.table, width: Int(motion.width))
            module.tableRevision = motion.tableRevision
        }
        guard motion.hasUniforms else { return }
        let uniforms = span(motion.uniforms)
        motionUniforms = Array(uniforms.bindMemory(to: Float.self))
        for chunk in module.chunks ?? [] {
            chunk.drawables.forEach { materials.setMotionUniforms($0.instance, motionUniforms) }
        }
    }

    private func uploadMotionTable(_ module: ModuleInstances, _ table: Sceneapi_V1_Span, width: Int) {
        var offset = Int(table.offset)
        let end = Int(table.offset + table.length)
        for chunk in module.chunks ?? [] {
            let length = chunk.rows * width * 16
            if offset + length > end { return }
            materials.uploadInstances(chunk.texture, rows: span(.with { $0.offset = UInt32(offset); $0.length = UInt32(length) }), columns: width, height: chunk.rows)
            offset += length
        }
    }

    private func uploadModule(_ module: ModuleInstances, _ transforms: Sceneapi_V1_Span?) {
        guard let transforms else { return }
        var offset = Int(transforms.offset)
        let end = Int(transforms.offset + transforms.length)
        for chunk in module.chunks ?? [] {
            let length = chunk.rows * matrixSize * 4
            if offset + length > end { return }
            uploadChunk(chunk, span(.with { $0.offset = UInt32(offset); $0.length = UInt32(length) }))
            offset += length
        }
    }

    private func uploadChunk(_ chunk: ModuleChunk, _ rows: UnsafeRawBufferPointer) {
        if let basis = chunk.basis, isBasisUnchanged(basis, rows, chunk.rows) {
            _ = materials.uploadInstancePositions(chunk.texture, rows: rows, count: chunk.rows)
            return
        }
        materials.uploadInstances(chunk.texture, rows: rows, columns: MaterialLibrary.instanceColumns, height: chunk.rows)
        if chunk.basis != nil {
            chunk.basis = nil
            chunk.basisRetryIn = 30
        } else if chunk.basisRetryIn > 0 {
            chunk.basisRetryIn -= 1
        } else {
            chunk.basis = copyBasis(rows, chunk.rows)
        }
    }

    private func isBasisUnchanged(_ basis: [UInt64], _ rows: UnsafeRawBufferPointer, _ count: Int) -> Bool {
        for row in 0..<count {
            for index in 0..<6 where rows.loadUnaligned(fromByteOffset: (row * 8 + index) * 8, as: UInt64.self) != basis[row * 6 + index] {
                return false
            }
        }
        return true
    }

    private func copyBasis(_ rows: UnsafeRawBufferPointer, _ count: Int) -> [UInt64] {
        var basis = [UInt64](repeating: 0, count: count * 6)
        for row in 0..<count {
            for index in 0..<6 { basis[row * 6 + index] = rows.loadUnaligned(fromByteOffset: (row * 8 + index) * 8, as: UInt64.self) }
        }
        return basis
    }

    private func readVisibility() -> Bool {
        let flags = frame.nodeVisible
        if visible == flags { return false }
        visible = flags
        return true
    }

    private func isVisible(_ node: Int) -> Bool {
        node >= 0 && node < visible.count && visible[visible.startIndex + node] != 0
    }

    private func isCollapsed(_ node: Int) -> Bool {
        guard readWorld(node) else { return false }
        return (0..<3).allSatisfy { column in
            let start = column * 4
            return matrix[start] * matrix[start] + matrix[start + 1] * matrix[start + 1] + matrix[start + 2] * matrix[start + 2] == 0
        }
    }

    private func toggle(_ entity: UInt32, _ current: Bool, _ show: Bool) -> Bool {
        guard show != current else { return current }
        if show { skf_stage_add(stage.stage, entity) } else { skf_stage_remove(stage.stage, entity) }
        return show
    }

    private func readWorld(_ node: Int) -> Bool {
        let worlds = span(frame.nodeWorlds)
        guard node >= 0, (node + 1) * matrixSize * 4 <= worlds.count, let base = worlds.baseAddress else { return false }
        matrix.withUnsafeMutableBytes { $0.baseAddress!.copyMemory(from: base.advanced(by: node * matrixSize * 4), byteCount: matrixSize * 4) }
        return true
    }

    private func setWorld(_ entity: UInt32, _ node: Int) {
        guard readWorld(node) else { return }
        skf_transform_set(engine, entity, matrix)
    }

    private func applyAperture(_ fNumber: Float) {
        let n = min(max(fNumber, 0.5), 64)
        let scale = (n * n) / (defaultAperture * defaultAperture)
        let shutter = min(max(defaultShutter * scale, 1 / 25000), 60)
        skf_stage_set_exposure(stage.stage, n, shutter, defaultIso * defaultShutter * scale / shutter)
    }

    func close() {
        skf_engine_flush_and_wait(engine)
        moduleSlots.forEach { $0.compactMap { $0 }.forEach(destroyModule) }
        moduleSlots.removeAll()
        generatedMeshes.forEach { $0.close() }
        for node in meshNodes {
            skf_stage_remove(stage.stage, node.entity)
            skf_entity_destroy(engine, node.entity)
        }
        for node in lightNodes {
            skf_stage_remove(stage.stage, node.entity)
            skf_entity_destroy(engine, node.entity)
        }
        geometry.close()
        materials.close()
    }
}

extension Array {
    subscript(safe index: Int) -> Element? {
        index >= 0 && index < count ? self[index] : nil
    }
}

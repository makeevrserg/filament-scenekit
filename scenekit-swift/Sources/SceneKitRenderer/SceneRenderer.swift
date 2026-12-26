import Foundation
import SceneKitCore
import SceneKitFilament

internal final class SceneRenderer {
    private enum Deferred {
        case lsystem(GeneratedMesh)
        case mesh(Int)
        case module(Int, Int)
    }

    private static let matrixSize: Int = 16
    internal static let matrixBytes: Int = matrixSize * MemoryLayout<Float>.stride
    internal static let matrixColumnSize: Int = 4
    internal static let basisColumnCount: Int = 3
    internal static let basisWordCount: Int = 6
    internal static let basisRetryFrames: Int = 30
    private static let maxInstanceRows: Int = 16_384
    internal static let defaultAperture: Float = 16
    internal static let defaultShutterRate: Float = 125
    internal static let defaultIso: Float = 100
    internal static let minimumAperture: Float = 0.5
    internal static let maximumAperture: Float = 64
    internal static let maximumShutterRate: Float = 25_000
    internal static let maximumShutterSeconds: Float = 60
    internal static let sphereFactor: Float = 4
    internal static let propertyPathPrefixCount: Int = 2
    private static let deferredBudgetNanoseconds: UInt64 = 2_000_000

    internal let stage: SceneStage
    internal let engine: OpaquePointer
    private let folder: SceneFolder
    internal let core: SkCore
    internal let description: Sceneapi_V1_SceneDescription
    internal let cameraNode: Int
    internal let activeCamera: Sceneapi_V1_CameraDesc?
    internal var data: UnsafeRawBufferPointer = .init(start: nil, count: 0)
    private var seenRevision: UInt64 = 0
    internal var isFullApplyPending: Bool = true
    internal var frame: Sceneapi_V1_Frame = .init()
    internal var stats: SceneKitFrameStats = .init()
    internal let castsShadows: Bool
    internal let look: SceneLook
    internal let materials: MaterialLibrary
    internal let geometry: GeometryFactory
    internal var geometryByDatablock: [String: DatablockGeometry?] = [:]
    internal var deformedNodeIndexes: Set<Int> = []
    internal var deformedNodes: [DeformedNode] = []
    internal var meshNodes: [MeshNode] = []
    internal var lightNodes: [LightNode] = []
    internal var moduleSlots: [[ModuleInstances?]] = []
    internal var pendingMeshes: [Int: Sceneapi_V1_NodeDesc] = [:]
    internal var pendingLsystems: Set<Int> = []
    private var deferred: [Deferred] = []
    internal var generatedMeshes: [GeneratedMesh] = []
    internal var routes: [PropertyRoute] = []
    internal var lightTargets: [String: LightTarget] = [:]
    internal var lightUpdates: [LightTarget] = []
    internal let chunkRows: Int
    internal var matrix: [Float] = .init(repeating: 0, count: matrixSize)
    internal var motionUniforms: [Float] = []
    internal var visible: Data = .init()
    internal var nodeChanged: [Bool]
    internal let bindingSpecs: [BindingSpec]

    internal init(stage: SceneStage, folder: SceneFolder) throws {
        self.stage = stage
        engine = stage.engine
        self.folder = folder
        let packed: Data? = folder.data("packed/manifest.json")
        guard let manifest = packed ?? folder.data("manifest.json") else {
            throw SceneLoadError.manifestMissing(folder.url)
        }
        core = try SkCore.loadBytes(manifestJson: manifest, moduleColors: false)
        description = try Sceneapi_V1_SceneDescription(serializedBytes: core.description())
        cameraNode = description.hasCameraNode ? Int(description.cameraNode) : -1
        let cameraIndex: Int =
            description.nodes[safe: cameraNode].flatMap { $0.hasCamera ? Int($0.camera) : nil } ?? -1
        activeCamera = description.cameras[safe: cameraIndex]
        nodeChanged = [Bool](repeating: false, count: description.nodes.count)
        chunkRows = min(Self.maxInstanceRows, stage.runtime.maxTextureSize)
        bindingSpecs = description.bindings.compactMap(BindingSpec.fromDescription)
        let lights: [Sceneapi_V1_LightDesc] = description.nodes.compactMap { [lights = description.lights] node in
            node.hasLight ? lights[safe: Int(node.light)] : nil
        }
        let hasShadowCasters: Bool = lights.contains(where: \.castShadows)
        castsShadows = hasShadowCasters
        let initialView: FrameView = core.frame()
        let initialFrame: Sceneapi_V1_Frame = try initialView.decodeFrame()
        frame = initialFrame
        seenRevision = initialView.revision
        data = initialView.dataBuffer
        look = SceneLook(
            stage: stage.stage,
            view: description.hasView ? description.view : nil,
            environment: description.hasEnvironment ? description.environment : nil,
            castsShadows: castsShadows,
            folder: folder
        )
        materials = MaterialLibrary(
            runtime: stage.runtime,
            folder: folder,
            paramsRoot: packed != nil ? "packed/materials" : "materials",
            description: description,
            compileVariants: CompileVariants(
                flags: skf_stage_view_flags(stage.stage),
                description: description,
                firstVisible: initialFrame.nodeVisible,
                sceneLights: lights,
                castsShadows: hasShadowCasters
            )
        )
        geometry = GeometryFactory(engine: stage.engine, folder: folder)
        try enableMotion()
        prepareGeneratedMeshes()
        build()
    }

    private func prepareGeneratedMeshes() {
        deformedNodeIndexes = Set(frame.deformers.map { Int($0.node) })
        generatedMeshes = frame.lsystems.enumerated().compactMap { slot, info in
            guard info.hasLsystem, info.hasNode, let recipe = description.lsystems[safe: Int(info.lsystem)] else {
                return nil
            }
            return GeneratedMesh(
                engine: engine,
                stage: stage.stage,
                materials: materials,
                receivesShadows: castsShadows,
                id: recipe.id,
                node: Int(info.node),
                slot: slot
            )
        }
    }

    private func build() {
        _ = readVisibility()
        prepareFirstFrameMaterials()
        skf_engine_flush(engine)
        for (index, node) in description.nodes.enumerated() {
            switch node.kind {
            case .mesh:
                if isVisible(index) { buildMeshNode(index, node) } else { deferMeshNode(index, node) }

            case .light:
                buildLightNode(index, node)

            default:
                break
            }
        }
        for mesh in generatedMeshes where !isVisible(mesh.node) { pendingLsystems.insert(mesh.slot) }
        routes = description.propertyPointers.map(buildRoute)
        lightUpdates = Array(lightTargets.values)
        applyAperture(activeCamera?.aperture ?? Self.defaultAperture)
        if let lens = activeCamera { stage.setLens(yfov: lens.yfov, near: lens.near, far: lens.far) }
        applyFrame()
        queueDeferred()
    }

    private func queueDeferred() {
        deferred = pendingMeshes.keys.sorted().map(Deferred.mesh)
        for mesh in generatedMeshes where pendingLsystems.contains(mesh.slot) {
            deferred.append(.lsystem(mesh))
        }
        for (generator, slots) in moduleSlots.enumerated() {
            for (slot, module) in slots.enumerated() where module?.didBuildChunks == false {
                deferred.append(.module(generator, slot))
            }
        }
        deferred.reverse()
        if deferred.isEmpty {
            geometry.finishPreparing()
        }
    }

    internal func buildDeferred() {
        guard !deferred.isEmpty else {
            return
        }
        let deadline: UInt64 = DispatchTime.now().uptimeNanoseconds + Self.deferredBudgetNanoseconds
        repeat {
            switch deferred.removeLast() {
            case let .mesh(index):
                if let node = pendingMeshes.removeValue(forKey: index) {
                    buildMeshNode(index, node)
                }

            case let .lsystem(mesh):
                if pendingLsystems.remove(mesh.slot) != nil {
                    applyGeneratedMesh(mesh, true)
                }

            case let .module(index, slot):
                if
                    let generator = frame.generators[safe: index],
                    generator.hasNode,
                    let slots = moduleSlots[safe: index],
                    let module = slots[safe: slot].flatMap(\.self),
                    !module.didBuildChunks {
                    _ = buildModuleChunks(module, node: Int(generator.node))
                }
            }
        } while !deferred.isEmpty && DispatchTime.now().uptimeNanoseconds < deadline
        if deferred.isEmpty {
            geometry.finishPreparing()
        }
    }

    internal func restart() {
        var command: Sceneapi_V1_Command = .init()
        command.reset = Sceneapi_V1_Reset()
        send(command, what: "reset")
        reapplyReplacedScene()
    }

    internal func step(_ seconds: Float) {
        let start: UInt64 = DispatchTime.now().uptimeNanoseconds
        let view: FrameView = core.tick(dtSeconds: seconds)
        let ticked: UInt64 = DispatchTime.now().uptimeNanoseconds
        stats.tickNanos += ticked - start
        defer { stats.applyNanos += DispatchTime.now().uptimeNanoseconds - ticked }
        if !view.changed, view.revision == seenRevision + 1 {
            data = view.dataBuffer
            seenRevision = view.revision
            return
        }
        guard let decoded = try? decode(view) else {
            return
        }
        frame = decoded
        applyFrame()
    }

    internal func decode(_ view: FrameView) throws -> Sceneapi_V1_Frame {
        if view.revision != seenRevision + 1 { isFullApplyPending = true }
        seenRevision = view.revision
        data = view.dataBuffer
        return try view.decodeFrame()
    }

    internal func span(_ span: Sceneapi_V1_Span) -> UnsafeRawBufferPointer {
        guard let base = data.baseAddress, Int(span.offset) + Int(span.length) <= data.count else {
            return UnsafeRawBufferPointer(start: nil, count: 0)
        }
        return UnsafeRawBufferPointer(start: base.advanced(by: Int(span.offset)), count: Int(span.length))
    }

    internal func close() {
        skf_engine_flush_and_wait(engine)
        moduleSlots.forEach { $0.compactMap(\.self).forEach(destroyModule) }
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

    deinit {}
}

extension SceneRenderer {
    private func reapplyReplacedScene() {
        guard let decoded = try? decode(core.frame()) else {
            return
        }
        frame = decoded
        generatedMeshes.forEach { $0.invalidate() }
        applyFrame()
    }

    @discardableResult
    internal func selectSlot(_ slotId: String) -> Bool {
        guard core.selectSlot(slotId: slotId) else {
            return false
        }
        reapplyReplacedScene()
        return true
    }

    @discardableResult
    internal func dropSlot(_ slotId: String) -> Bool {
        guard core.dropSlot(slotId: slotId) else {
            return false
        }
        reapplyReplacedScene()
        return true
    }
}

extension Array {
    internal subscript(safe index: Int) -> Element? {
        index >= 0 && index < count ? self[index] : nil
    }
}

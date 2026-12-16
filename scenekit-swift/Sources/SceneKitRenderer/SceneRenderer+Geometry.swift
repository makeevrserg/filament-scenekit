import Foundation
import SceneKitCore
import SceneKitFilament

extension SceneRenderer {
    internal func applyDeformers() {
        for state in frame.deformers {
            guard let node = deformedNodes.first(where: { $0.node == Int(state.node) }) else { continue }
            applyDeformer(state.revision, node)
        }
    }

    private func applyDeformer(_ revision: UInt64, _ node: DeformedNode) {
        guard revision != node.revision else {
            return
        }
        node.revision = revision
        for part in node.parts {
            let bent: DeformedMesh = core.deformMesh(
                nodeUid: node.uid,
                positions: part.data.positions.bytes,
                normals: part.data.normals.bytes
            )
            let normals: [Float] = bent.normals.floats()
            geometry.reshape(part, positions: bent.positions.floats(), normals: normals)
        }
    }

    internal func geometryFor(_ block: Sceneapi_V1_DatablockDesc) -> DatablockGeometry? {
        if let cached = geometryByDatablock[block.uid] {
            return cached
        }
        let built: DatablockGeometry? = geometry.build(block)
        geometryByDatablock[block.uid] = built
        return built
    }

    internal func datablock(_ node: Sceneapi_V1_NodeDesc) -> Sceneapi_V1_DatablockDesc? {
        node.hasDatablock ? description.datablocks[safe: Int(node.datablock)] : nil
    }

    internal func datablock(_ module: Sceneapi_V1_ModuleFrame) -> Sceneapi_V1_DatablockDesc? {
        module.hasDatablock ? description.datablocks[safe: Int(module.datablock)] : nil
    }

    internal func buildMeshNode(_ index: Int, _ node: Sceneapi_V1_NodeDesc) {
        guard !node.clonerSource, let block = datablock(node) else {
            return
        }
        let built: DatablockGeometry?
        if deformedNodeIndexes.contains(index) {
            built = geometry.build(block)
            if let built { deformedNodes.append(DeformedNode(node: index, uid: node.uid, parts: built.parts)) }
        } else {
            built = geometryFor(block)
        }
        guard let geo = built else {
            return
        }
        let kind: MeshKind = geo.procedural ? .generated : .imported
        let drawables: [Drawable] = geo.parts.compactMap { part -> Drawable? in
            guard let id = part.materialId, let instance = materials.shared(id, kind: kind) else {
                return nil
            }
            return Drawable(part: part, materialId: id, instance: instance)
        }
        if drawables.isEmpty {
            print("mesh node \(node.name) has no drawable material")
            return
        }
        let entity: UInt32 = renderable(drawables, instances: 0)
        setWorld(entity, index)
        meshNodes.append(MeshNode(node: index, entity: entity, clearable: materials.clearable(drawables.map(\.materialId))))
        if let state = frame.deformers.first(where: { Int($0.node) == index }),
            let deformed = deformedNodes.first(where: { $0.node == index }) {
            applyDeformer(state.revision, deformed)
        }
    }

    internal func deferMeshNode(_ index: Int, _ node: Sceneapi_V1_NodeDesc) {
        guard isDrawnMesh(node), datablock(node) != nil else {
            return
        }
        pendingMeshes[index] = node
    }

    internal func buildVisiblePendingMeshes() {
        for index in pendingMeshes.keys.sorted() where isVisible(index) {
            if let node = pendingMeshes.removeValue(forKey: index) { buildMeshNode(index, node) }
        }
    }

    internal func prepareFirstFrameMaterials() {
        for (index, node) in description.nodes.enumerated() {
            guard let block = datablock(node), isDrawnMesh(node), isVisible(index) else { continue }
            let kind: MeshKind = block.hasProcedural ? .generated : .imported
            materialIds(block).forEach { materials.prepare($0, kind: kind, priority: SKFCompileHigh) }
        }
        for generator in frame.generators {
            let isShown: Bool = generator.hasNode && isVisible(Int(generator.node))
            for module in generator.modules {
                guard isShown, module.count > .zero, let block = datablock(module) else { continue }
                materialIds(block).forEach { material in
                    materials.prepare(material, kind: moduleKind(module), priority: SKFCompileHigh)
                }
            }
        }
        for lsystem in frame.lsystems {
            guard lsystem.hasLsystem, lsystem.hasNode, isVisible(Int(lsystem.node)),
                let recipe = description.lsystems[safe: Int(lsystem.lsystem)]
            else { continue }
            if recipe.hasTrunkMaterial {
                materials.prepare(
                    recipe.trunkMaterial,
                    kind: materials.hasFlow(recipe.trunkMaterial) ? .flow : .generated,
                    priority: SKFCompileHigh
                )
            }
            recipe.penMaterials.forEach { materials.prepare($0, kind: .generated, priority: SKFCompileHigh) }
        }
    }

    private func isDrawnMesh(_ node: Sceneapi_V1_NodeDesc) -> Bool {
        node.kind == .mesh && !node.clonerSource
    }

    internal func materialIds(_ block: Sceneapi_V1_DatablockDesc) -> [String] {
        if block.hasProcedural {
            return block.procedural.hasMaterial ? [block.procedural.material] : []
        }
        return block.primitives.primitives.compactMap { $0.hasMaterial ? $0.material : nil }
    }

    internal func lightType(_ light: Sceneapi_V1_LightDesc) -> SKFLightType {
        switch light.lightType {
        case .point:
            SKFLightPoint

        case .spot:
            SKFLightSpot

        default:
            SKFLightDirectional
        }
    }

    internal func buildLightNode(_ index: Int, _ node: Sceneapi_V1_NodeDesc) {
        guard node.hasLight, let light = description.lights[safe: Int(node.light)] else {
            return
        }
        let type: SKFLightType = lightType(light)
        let entity: UInt32 = skf_entity_create(engine, true)
        skf_light_create(engine, entity, type, light.castShadows)
        let color: Sceneapi_V1_Rgb =
            light.hasColor
            ? light.color
            : Sceneapi_V1_Rgb.with { rgb in
                rgb.r = 1
                rgb.g = 1
                rgb.b = 1
            }
        skf_light_set_color(engine, entity, color.r, color.g, color.b)
        if type == SKFLightSpot { skf_light_set_spot_cone(engine, entity, light.innerCone, light.outerCone) }
        setIntensity(entity, type, light.intensity)
        if light.range > 0 { skf_light_set_falloff(engine, entity, light.range) }
        lightNodes.append(LightNode(node: index, entity: entity, light: light, intensity: light.intensity))
    }

    internal func renderable(_ drawables: [Drawable], instances: Int) -> UInt32 {
        let entity: UInt32 = skf_entity_create(engine, true)
        let shadows: Bool = castsShadows && !drawables.contains { materials.blending($0.materialId) == "add" }
        let builder: OpaquePointer? = skf_renderable_begin(drawables.count)
        for (index, drawable) in drawables.enumerated() {
            skf_renderable_geometry(
                builder,
                index,
                drawable.part.vertices,
                drawable.part.indices,
                0,
                drawable.part.data.indices.count
            )
            skf_renderable_material(builder, index, drawable.instance)
        }
        skf_renderable_build(builder, engine, entity, drawables[0].part.box, shadows, shadows, UInt16(instances))
        return entity
    }
}

import Foundation
import SceneKitFilament

extension SceneRenderer {
    internal var motionMode: MotionMode { .current }

    internal func buildModuleChunks(_ module: ModuleInstances, node: Int) -> [ModuleChunk] {
        let chunks: [ModuleChunk] = buildChunks(
            datablock: module.datablock,
            count: module.count,
            motionWidth: module.motionWidth
        )
        if chunks.isEmpty {
            print(
                "generator module datablock=\(String(describing: module.datablock)) " +
                    "count=\(module.count) has nothing to draw"
            )
        }
        module.chunks = chunks
        module.tableRevision = nil
        chunks.forEach { setWorld($0.entity, node) }
        return chunks
    }

    private func buildChunks(datablock: UInt32?, count: Int, motionWidth: Int) -> [ModuleChunk] {
        let usesPass: Bool = motionWidth > 0 && motionMode == .pass
        let kind: MeshKind = motionWidth > 0 && !usesPass ? .motion : .instanced
        guard let datablock, let block = description.datablocks[safe: Int(datablock)], let geo = geometryFor(block)
        else {
            return []
        }
        let passMaterial: OpaquePointer? = usesPass
            ? geo.parts.lazy.compactMap(\.materialId).compactMap(materials.motionPassMaterial).first
            : nil
        if usesPass, passMaterial == nil {
            return []
        }
        return stride(from: 0, to: count, by: chunkRows).compactMap { start in
            let rows: Int = min(chunkRows, count - start)
            let texture: OpaquePointer = materials.createInstanceTexture(
                rows: rows,
                columns: motionWidth > 0 ? motionWidth : MaterialLibrary.instanceColumns
            )
            let pass: OpaquePointer? = passMaterial.flatMap { material in
                skf_motion_pass_create(stage.stage, material, texture, UInt32(rows))
            }
            let transforms: OpaquePointer = pass.flatMap(skf_motion_pass_output) ?? texture
            let drawables: [Drawable] = geo.parts.compactMap { part -> Drawable? in
                guard let id = part.materialId,
                    let instance = materials.instantiate(id, kind: kind, instanceTransforms: transforms)
                else {
                    return nil
                }
                return Drawable(part: part, materialId: id, instance: instance)
            }
            if drawables.isEmpty {
                if let pass { skf_motion_pass_destroy(stage.stage, pass) }
                materials.releaseTexture(texture)
                return nil
            }
            return ModuleChunk(
                entity: renderable(drawables, instances: rows),
                rows: rows,
                texture: texture,
                drawables: drawables,
                pass: pass
            )
        }
    }

    internal func destroyModule(_ module: ModuleInstances) {
        for chunk in module.chunks {
            skf_stage_remove(stage.stage, chunk.entity)
            skf_entity_destroy(engine, chunk.entity)
            chunk.drawables.forEach { materials.release($0.materialId, instance: $0.instance) }
            if let pass = chunk.pass { skf_motion_pass_destroy(stage.stage, pass) }
            materials.releaseTexture(chunk.texture)
        }
    }

    internal func applyGenerators(_ isVisibilityPass: Bool) {
        for (index, generator) in frame.generators.enumerated() {
            if index == moduleSlots.count { moduleSlots.append([]) }
            for (slot, module) in generator.modules.enumerated() {
                if slot == moduleSlots[index].count { moduleSlots[index].append(nil) }
                moduleSlots[index][slot] = updateModule(
                    generator,
                    module,
                    moduleSlots[index][slot],
                    isVisibilityPass
                )
            }
            while moduleSlots[index].count > generator.modules.count {
                if let module = moduleSlots[index].removeLast() { destroyModule(module) }
            }
        }
        while moduleSlots.count > frame.generators.count {
            moduleSlots.removeLast().compactMap(\.self).forEach(destroyModule)
        }
    }

    internal func applyGeneratedMesh(_ mesh: GeneratedMesh, _ isVisibilityPass: Bool) {
        let state: Sceneapi_V1_LSystemFrame? = frame.lsystems[safe: mesh.slot]
        let targetEpoch: UInt64 = state?.epoch ?? 0
        let isReshaped: Bool = targetEpoch != mesh.epoch
        if isReshaped {
            if let view = core.lsystemGeometry(id: mesh.id) {
                mesh.update(view)
            } else {
                mesh.clear(epoch: targetEpoch)
            }
        }
        mesh.pulses(state?.hasPulses == true ? state?.pulses : nil, revision: state?.pulsesRevision ?? 0, data: data)
        let isPlaced: Bool =
            isReshaped || isVisibilityPass || (mesh.node < nodeChanged.count && nodeChanged[mesh.node])
        if isPlaced, readWorld(mesh.node) { mesh.place(matrix, show: isVisible(mesh.node)) }
    }

    private func updateModule(
        _ generator: Sceneapi_V1_GeneratorFrame,
        _ module: Sceneapi_V1_ModuleFrame,
        _ existing: ModuleInstances?,
        _ isVisibilityPass: Bool
    ) -> ModuleInstances? {
        let count: Int = .init(module.count)
        let datablock: UInt32? = module.hasDatablock ? module.datablock : nil
        let motionWidth: Int = module.hasMotion ? Int(module.motion.width) : 0
        let reused: ModuleInstances? = existing.flatMap { candidate in
            let matches: Bool = candidate.count == count && candidate.datablock == datablock &&
                candidate.motionWidth == motionWidth
            return matches ? candidate : nil
        }
        if reused == nil, let existing { destroyModule(existing) }
        guard count > 0, generator.hasNode else {
            return nil
        }
        let node: Int = .init(generator.node)
        let target: ModuleInstances =
            reused ?? ModuleInstances(count: count, datablock: datablock, motionWidth: motionWidth)
        let isNew: Bool = reused == nil
        let isMoved: Bool = isNew || (node < nodeChanged.count && nodeChanged[node])
        let wasCollapsed: Bool = target.isCollapsed
        if isMoved { target.isCollapsed = isCollapsed(node) }
        let isToggled: Bool = isNew || isVisibilityPass || wasCollapsed != target.isCollapsed
        let show: Bool = isVisible(node) && !target.isCollapsed
        let isBuilt: Bool = target.didBuildChunks
        let chunks: [ModuleChunk] = !isBuilt && show ? buildModuleChunks(target, node: node) : target.chunks
        if show, target.revision != module.revision {
            if module.hasMotion {
                uploadMotion(target, module.motion)
            } else {
                uploadModule(target, module.hasTransforms ? module.transforms : nil)
            }
            target.revision = module.revision
        }
        for chunk in chunks {
            if isMoved, isBuilt { setWorld(chunk.entity, node) }
            if isToggled {
                chunk.inScene = toggle(chunk.entity, chunk.inScene, show)
                if let pass = chunk.pass { skf_motion_pass_set_enabled(pass, chunk.inScene) }
            }
        }
        return target
    }

    internal func moduleKind(_ module: Sceneapi_V1_ModuleFrame) -> MeshKind {
        module.hasMotion && motionMode == .vertex ? .motion : .instanced
    }

    internal func enableMotion() throws {
        guard motionMode != .cpu else {
            return
        }
        let datablocks: [Int] = description.datablocks.indices.filter { index in
            let ids: [String] = materialIds(description.datablocks[index])
            let isSupported: (String) -> Bool = motionMode == .pass ? materials.hasMotionPass : materials.hasMotion
            return !ids.isEmpty && ids.allSatisfy(isSupported)
        }
        guard !datablocks.isEmpty else {
            return
        }
        var command: Sceneapi_V1_Command = .init()
        command.setMotion = .with { $0.datablocks = datablocks.map(UInt32.init) }
        send(command, what: "motion")
        frame = try decode(core.frame())
    }

    private func uploadMotion(_ module: ModuleInstances, _ motion: Sceneapi_V1_MotionFrame) {
        if motion.hasTable, module.tableRevision != motion.tableRevision {
            uploadMotionTable(module, motion.table, width: Int(motion.width))
            module.tableRevision = motion.tableRevision
        }
        guard motion.hasUniforms else {
            return
        }
        let uniforms: UnsafeRawBufferPointer = span(motion.uniforms)
        motionUniforms = Array(uniforms.bindMemory(to: Float.self))
        for chunk in module.chunks {
            if let pass = chunk.pass {
                motionUniforms.withUnsafeBufferPointer { skf_motion_pass_set_uniforms(pass, $0.baseAddress, $0.count) }
            } else {
                chunk.drawables.forEach { materials.setMotionUniforms($0.instance, motionUniforms) }
            }
        }
    }

    private func uploadMotionTable(_ module: ModuleInstances, _ table: Sceneapi_V1_Span, width: Int) {
        var offset: Int = .init(table.offset)
        let end: Int = .init(table.offset + table.length)
        for chunk in module.chunks {
            let length: Int = chunk.rows * width * MemoryLayout<SIMD4<Float>>.stride
            if offset + length > end {
                return
            }
            materials.uploadInstances(
                chunk.texture,
                rows: span(
                    .with { slice in
                        slice.offset = UInt32(offset)
                        slice.length = UInt32(length)
                    }
                ),
                columns: width,
                height: chunk.rows
            )
            offset += length
        }
    }

    private func uploadModule(_ module: ModuleInstances, _ transforms: Sceneapi_V1_Span?) {
        guard let transforms else {
            return
        }
        var offset: Int = .init(transforms.offset)
        let end: Int = .init(transforms.offset + transforms.length)
        for chunk in module.chunks {
            let length: Int = chunk.rows * Self.matrixBytes
            if offset + length > end {
                return
            }
            uploadChunk(
                chunk,
                span(
                    .with { slice in
                        slice.offset = UInt32(offset)
                        slice.length = UInt32(length)
                    }
                )
            )
            offset += length
        }
    }

    private func uploadChunk(_ chunk: ModuleChunk, _ rows: UnsafeRawBufferPointer) {
        if !chunk.basis.isEmpty, isBasisUnchanged(chunk.basis, rows, chunk.rows) {
            _ = materials.uploadInstancePositions(chunk.texture, rows: rows, count: chunk.rows)
            return
        }
        materials.uploadInstances(
            chunk.texture,
            rows: rows,
            columns: MaterialLibrary.instanceColumns,
            height: chunk.rows
        )
        if !chunk.basis.isEmpty {
            chunk.basis.removeAll()
            chunk.basisRetryIn = Self.basisRetryFrames
        } else if chunk.basisRetryIn > 0 {
            chunk.basisRetryIn -= 1
        } else {
            chunk.basis = copyBasis(rows, chunk.rows)
        }
    }

    private func isBasisUnchanged(_ basis: [UInt64], _ rows: UnsafeRawBufferPointer, _ count: Int) -> Bool {
        for row in 0..<count {
            for index in 0..<Self.basisWordCount
            where basisWord(rows, row: row, index: index) != basis[row * Self.basisWordCount + index] {
                return false
            }
        }
        return true
    }

    private func copyBasis(_ rows: UnsafeRawBufferPointer, _ count: Int) -> [UInt64] {
        var basis: [UInt64] = .init(repeating: 0, count: count * Self.basisWordCount)
        for row in 0..<count {
            for index in 0..<Self.basisWordCount {
                basis[row * Self.basisWordCount + index] = basisWord(rows, row: row, index: index)
            }
        }
        return basis
    }

    private func basisWord(_ rows: UnsafeRawBufferPointer, row: Int, index: Int) -> UInt64 {
        let offset: Int = row * Self.matrixBytes + index * MemoryLayout<UInt64>.stride
        return rows.loadUnaligned(fromByteOffset: offset, as: UInt64.self)
    }
}

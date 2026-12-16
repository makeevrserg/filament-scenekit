import Foundation
import SceneKitFilament

extension SceneRenderer {
    internal func applyFrame() {
        let isFull: Bool = isFullApplyPending
        isFullApplyPending = false
        applyProperties()
        applyDeformers()
        markChangedNodes(isFull)
        let isVisibilityPass: Bool = readVisibility() || isFull
        if isVisibilityPass { buildVisiblePendingMeshes() }
        for mesh in meshNodes {
            if nodeChanged[mesh.node] { setWorld(mesh.entity, mesh.node) }
            if isVisibilityPass || !mesh.clearable.isEmpty {
                mesh.inScene = toggle(mesh.entity, mesh.inScene, isVisible(mesh.node) && !mesh.isClear)
            }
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
            let wasPending: Bool = pendingLsystems.remove(mesh.slot) != nil
            applyGeneratedMesh(mesh, isVisibilityPass || wasPending)
        }
        stage.isStale = true
    }

    private func markChangedNodes(_ isFull: Bool) {
        for index in nodeChanged.indices { nodeChanged[index] = isFull }
        for node in frame.changedNodes where Int(node) < nodeChanged.count { nodeChanged[Int(node)] = true }
    }

    internal func readVisibility() -> Bool {
        let flags: Data = frame.nodeVisible
        if visible == flags {
            return false
        }
        visible = flags
        return true
    }

    internal func isVisible(_ node: Int) -> Bool {
        node >= 0 && node < visible.count && visible[visible.startIndex + node] != 0
    }

    internal func isCollapsed(_ node: Int) -> Bool {
        guard readWorld(node) else {
            return false
        }
        return (0..<Self.basisColumnCount).allSatisfy { column in
            let start: Int = column * Self.matrixColumnSize
            let end: Int = start + Self.basisColumnCount
            return matrix[start..<end].reduce(0) { $0 + $1 * $1 } == 0
        }
    }

    internal func toggle(_ entity: UInt32, _ current: Bool, _ show: Bool) -> Bool {
        guard show != current else {
            return current
        }
        if show { skf_stage_add(stage.stage, entity) } else { skf_stage_remove(stage.stage, entity) }
        return show
    }

    internal func readWorld(_ node: Int) -> Bool {
        let worlds: UnsafeRawBufferPointer = span(frame.nodeWorlds)
        guard let base = worlds.baseAddress, node >= 0, node < worlds.count / Self.matrixBytes else {
            return false
        }
        return matrix.withUnsafeMutableBytes { buffer in
            guard let destination = buffer.baseAddress else {
                return false
            }
            destination.copyMemory(from: base.advanced(by: node * Self.matrixBytes), byteCount: Self.matrixBytes)
            return true
        }
    }

    internal func setWorld(_ entity: UInt32, _ node: Int) {
        guard readWorld(node) else {
            return
        }
        skf_transform_set(engine, entity, matrix)
    }

    internal func applyAperture(_ fNumber: Float) {
        let aperture: Float = min(max(fNumber, Self.minimumAperture), Self.maximumAperture)
        let defaultShutter: Float = 1 / Self.defaultShutterRate
        let scale: Float = (aperture * aperture) / (Self.defaultAperture * Self.defaultAperture)
        let shutter: Float = min(max(defaultShutter * scale, 1 / Self.maximumShutterRate), Self.maximumShutterSeconds)
        skf_stage_set_exposure(stage.stage, aperture, shutter, Self.defaultIso * defaultShutter * scale / shutter)
    }
}

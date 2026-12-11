import Foundation
import SceneKitFilament

final class SceneStage {
    let runtime: SceneKitRuntime
    let engine: OpaquePointer
    let stage: OpaquePointer
    private var lens = (yfov: Float.pi / 3, near: Float(0.1), far: Float(1000))
    private var viewport = (width: 0, height: 0)
    var isStale = true

    init(runtime: SceneKitRuntime) {
        self.runtime = runtime
        engine = runtime.engine
        stage = skf_stage_create(engine)
    }

    func setViewport(width: Int, height: Int) {
        guard viewport != (width, height) else { return }
        viewport = (width, height)
        skf_stage_set_viewport(stage, UInt32(width), UInt32(height))
        updateProjection()
    }

    func setLens(yfov: Float, near: Float, far: Float) {
        guard lens != (yfov, near, far) else { return }
        lens = (yfov, near, far)
        updateProjection()
    }

    private func updateProjection() {
        let near = Double(lens.near)
        let far = Double(lens.far)
        if viewport.height <= 0 {
            skf_stage_set_vertical_fov(stage, Double(lens.yfov) * 180 / .pi, 9.0 / 16.0, near, far)
        } else {
            let top = near * tan(Double(lens.yfov) / 2)
            let right = top * Double(viewport.width) / Double(viewport.height)
            skf_stage_set_frustum(stage, -right, right, -top, top, near, far)
        }
        isStale = true
    }

    func close() {
        skf_stage_destroy(stage)
    }
}

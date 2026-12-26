import Darwin
import SceneKitFilament

internal final class SceneStage {
    private static let defaultYfovDivisor: Float = 3
    private static let fallbackAspectWidth: Double = 16
    private static let fallbackAspectHeight: Double = 9
    private static let halfAngleDivisor: Double = 2
    private static let degreesPerHalfTurn: Double = 180

    internal let runtime: SceneKitRuntime
    internal let engine: OpaquePointer
    internal let stage: OpaquePointer
    internal var isStale: Bool = true
    private var yfov: Float = .pi / defaultYfovDivisor
    private var near: Float = 0.1
    private var far: Float = 1_000
    private var viewport: (width: Int, height: Int) = (0, 0)
    private var viewCamera: ViewCamera?

    internal init(runtime: SceneKitRuntime) {
        self.runtime = runtime
        engine = runtime.engine
        stage = skf_stage_create(engine)
    }

    internal func setViewport(width: Int, height: Int) {
        guard viewport != (width, height) else {
            return
        }
        viewport = (width, height)
        skf_stage_set_viewport(stage, UInt32(width), UInt32(height))
        updateProjection()
    }

    internal func setLens(yfov: Float, near: Float, far: Float) {
        guard yfov != self.yfov || near != self.near || far != self.far else {
            return
        }
        self.yfov = yfov
        self.near = near
        self.far = far
        updateProjection()
    }

    internal func setCameraModel(_ model: [Float]) {
        guard viewCamera == nil else {
            return
        }
        skf_stage_set_camera_model(stage, model)
    }

    internal func setViewCamera(_ camera: ViewCamera) {
        viewCamera = camera
        skf_stage_set_camera_model(stage, camera.model)
        updateProjection()
    }

    internal func close() {
        skf_stage_destroy(stage)
    }

    private func updateProjection() {
        if let viewCamera {
            skf_stage_set_projection(stage, viewCamera.projection, viewCamera.near, viewCamera.far)
            isStale = true
            return
        }
        let nearPlane: Double = .init(near)
        let farPlane: Double = .init(far)
        if viewport.height <= 0 {
            let degrees: Double = Double(yfov) * Self.degreesPerHalfTurn / .pi
            let aspect: Double = Self.fallbackAspectHeight / Self.fallbackAspectWidth
            skf_stage_set_vertical_fov(stage, degrees, aspect, nearPlane, farPlane)
        } else {
            let top: Double = nearPlane * Darwin.tan(Double(yfov) / Self.halfAngleDivisor)
            let right: Double = top * Double(viewport.width) / Double(viewport.height)
            skf_stage_set_frustum(stage, -right, right, -top, top, nearPlane, farPlane)
        }
        isStale = true
    }

    deinit {}
}

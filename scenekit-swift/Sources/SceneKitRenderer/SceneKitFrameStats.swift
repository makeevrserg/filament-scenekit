public struct SceneKitFrameStats: Equatable, Sendable {
    public var framesDrawn: Int = 0
    public var framesDroppedByGpu: Int = 0
    public var tickNanos: UInt64 = 0
    public var applyNanos: UInt64 = 0

    public init() {}

    @preconcurrency
    @MainActor
    public init(scene: SceneKitScene) async {
        let core: SceneCore = scene.core
        self = await RenderLane.shared.run { core.renderer.stats }
    }
}

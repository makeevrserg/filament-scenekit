import CoreGraphics
import Foundation

/// A scene loaded from an exported folder, rendered on the shared render lane.
@preconcurrency
@MainActor
public final class SceneKitScene {
    /// The bindings the scene exposes, for ``setBinding(_:_:)`` and ``fire(_:)``.
    public let bindings: [BindingSpec]
    /// Whether the scene advances with the display clock.
    public private(set) var isPlaying: Bool = false
    /// The identifier of the active simulation slot.
    public private(set) var activeSlotId: String = ""
    /// The frame rate to render at, or `nil` for the display rate.
    public var targetFps: Int? {
        didSet {
            let fps: Int? = targetFps.flatMap { $0 > 0 ? $0 : nil }
            post { $0.targetFps = fps }
        }
    }

    internal let core: SceneCore

    /// Loads the scene in `folder` on the render lane.
    public init(folder: URL) async throws {
        core = try await RenderLane.shared.run { Result { try SceneCore(folder: folder) } }.get()
        bindings = core.renderer.bindingSpecs
    }

    /// Starts advancing the scene with the display clock.
    public func play() {
        isPlaying = true
        post { $0.isPlaying = true }
    }

    /// Stops advancing the scene; the last frame stays on screen.
    public func pause() {
        isPlaying = false
        post { $0.isPlaying = false }
    }

    /// Restarts the scene from its first frame.
    public func reset() {
        post { $0.reset() }
    }

    /// Switches the active simulation slot to `slotId`, preserving the previous slot's state.
    public func selectSlot(_ slotId: String) {
        guard activeSlotId != slotId else {
            return
        }
        activeSlotId = slotId
        post { $0.selectSlot(slotId) }
    }

    /// Drops the simulation slot `slotId`, resetting it if it is currently active.
    public func dropSlot(_ slotId: String) {
        post { $0.dropSlot(slotId) }
    }

    /// Sets the binding `name` to `value`.
    public func setBinding(_ name: String, _ value: BindingValue) {
        post { core in
            core.isDirty = true
            core.renderer.setBinding(name, value)
        }
    }

    /// Fires the trigger binding `name`.
    public func fire(_ name: String) {
        post { core in
            core.isDirty = true
            core.renderer.fire(name)
        }
    }

    /// Advances the scene by `seconds` and waits until the step is done.
    public func step(seconds: Float) async {
        let sceneCore: SceneCore = core
        await RenderLane.shared.run {
            sceneCore.renderer.step(seconds)
            sceneCore.isDirty = true
        }
    }

    /// Renders the current frame offscreen at `width` x `height` pixels.
    public func captureFrame(width: Int, height: Int) async -> CGImage? {
        let sceneCore: SceneCore = core
        return await RenderLane.shared.run { sceneCore.capture(width: width, height: height) }
    }

    private func post(_ block: @escaping (SceneCore) -> Void) {
        let sceneCore: SceneCore = core
        RenderLane.shared.post { block(sceneCore) }
    }

    deinit {
        let sceneCore: SceneCore = core
        RenderLane.shared.post { sceneCore.close() }
    }
}

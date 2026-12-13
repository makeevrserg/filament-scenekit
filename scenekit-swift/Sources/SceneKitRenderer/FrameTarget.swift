import QuartzCore
import SceneKitFilament

internal final class FrameTarget: NSObject {
    internal var scene: SceneCore? {
        didSet {
            oldValue?.onWake = nil
            scene?.onWake = { [weak self] in self?.wake() }
            scene?.resumeDisplay()
            isIdle = false
            updatePlayback()
        }
    }

    internal var visible: Bool = true {
        didSet {
            isIdle = false
            updatePlayback()
        }
    }

    private let layer: CAMetalLayer
    private var swapChain: OpaquePointer?
    private var link: CADisplayLink?
    private var size: (width: Int, height: Int) = (0, 0)
    private var linkFps: Int?
    private var isIdle: Bool = false

    internal init(layer: CAMetalLayer) {
        self.layer = layer
    }

    internal func createSwapChain() {
        swapChain = skf_swapchain_create(SceneKitRuntime.shared.engine, Unmanaged.passUnretained(layer).toOpaque())
    }

    internal func attach(_ newLink: CADisplayLink?) {
        link?.invalidate()
        link = newLink
        linkFps = nil
        isIdle = false
        scene?.resumeDisplay()
        updatePlayback()
        newLink?.add(to: .current, forMode: .common)
    }

    internal func resize(width: Int, height: Int) {
        size = (width, height)
        isIdle = false
        updatePlayback()
        layer.drawableSize = CGSize(width: width, height: height)
        scene?.stage.isStale = true
    }

    internal func close() {
        attach(nil)
        scene = nil
        guard let swapChain else {
            return
        }
        let engine: OpaquePointer = SceneKitRuntime.shared.engine
        skf_engine_flush_and_wait(engine)
        skf_swapchain_destroy(engine, swapChain)
        self.swapChain = nil
    }

    @objc
    internal func step(_ link: CADisplayLink) {
        guard let scene, let swapChain, size.width > 0, size.height > 0 else {
            return
        }
        if scene.targetFps != linkFps {
            linkFps = scene.targetFps
            link.preferredFrameRateRange = linkFps.map { fps in
                CAFrameRateRange(minimum: Float(fps), maximum: Float(fps), preferred: Float(fps))
            } ?? .default
        }
        scene.advance(to: link.targetTimestamp)
        scene.draw(into: swapChain, width: size.width, height: size.height)
        if !scene.isPlaying, !scene.isDirty, !scene.stage.isStale {
            isIdle = true
            link.isPaused = true
        }
    }

    private func wake() {
        guard isIdle else {
            return
        }
        isIdle = false
        updatePlayback()
    }

    private func updatePlayback() {
        guard let link else {
            return
        }
        let paused: Bool = isIdle || !visible || scene == nil || size.width <= 0 || size.height <= 0
        if link.isPaused, !paused {
            scene?.resumeDisplay()
        }
        link.isPaused = paused
    }

    deinit {}
}

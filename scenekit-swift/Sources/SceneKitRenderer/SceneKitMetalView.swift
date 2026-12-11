import QuartzCore
import SceneKitFilament

#if os(macOS)
import AppKit
public typealias PlatformView = NSView
#else
import UIKit
public typealias PlatformView = UIView
#endif

public final class SceneKitMetalView: PlatformView {
    public var scene: SceneKitScene? {
        didSet {
            guard scene !== oldValue else { return }
            let core = scene?.core
            onLane { $0.scene = core }
        }
    }

    public var isRenderVisible = true {
        didSet {
            guard oldValue != isRenderVisible else { return }
            let visible = isRenderVisible
            onLane { $0.visible = visible }
        }
    }

    private lazy var target = FrameTarget(layer: metalLayer)

    #if os(macOS)
    private var metalLayer: CAMetalLayer { layer as! CAMetalLayer }
    override public func makeBackingLayer() -> CALayer { CAMetalLayer() }
    #else
    override public class var layerClass: AnyClass { CAMetalLayer.self }
    private var metalLayer: CAMetalLayer { layer as! CAMetalLayer }
    #endif

    public init() {
        super.init(frame: .zero)
        #if os(macOS)
        wantsLayer = true
        #endif
        metalLayer.isOpaque = true
        onLane { $0.createSwapChain() }
    }

    required init?(coder: NSCoder) { nil }

    deinit {
        onLane { $0.close() }
    }

    #if os(macOS)
    override public func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        let link = window.map { _ in displayLink(target: target, selector: #selector(FrameTarget.step)) }
        onLane { $0.attach(link) }
    }

    override public func layout() {
        super.layout()
        resizeDrawable(scale: window?.backingScaleFactor ?? 2)
    }
    #else
    override public func didMoveToWindow() {
        super.didMoveToWindow()
        let link = window.map { _ in CADisplayLink(target: target, selector: #selector(FrameTarget.step)) }
        onLane { $0.attach(link) }
    }

    override public func layoutSubviews() {
        super.layoutSubviews()
        resizeDrawable(scale: window?.screen.scale ?? 3)
    }
    #endif

    private func resizeDrawable(scale: CGFloat) {
        metalLayer.contentsScale = scale
        let size = (width: Int(bounds.width * scale), height: Int(bounds.height * scale))
        onLane { $0.resize(width: size.width, height: size.height) }
    }

    private func onLane(_ block: @escaping (FrameTarget) -> Void) {
        let target = target
        RenderLane.shared.post { block(target) }
    }
}

final class FrameTarget: NSObject {
    private let layer: CAMetalLayer
    private var swapChain: OpaquePointer?
    private var link: CADisplayLink?
    private var size = (width: 0, height: 0)
    private var linkFps: Int?
    var scene: SceneCore? {
        didSet { scene?.resumeDisplay(); updatePlayback() }
    }

    var visible = true {
        didSet { updatePlayback() }
    }

    private func updatePlayback() {
        guard let link else { return }
        let paused = !visible || scene == nil || size.width <= 0 || size.height <= 0
        if link.isPaused && !paused { scene?.resumeDisplay() }
        link.isPaused = paused
    }

    init(layer: CAMetalLayer) {
        self.layer = layer
    }

    func createSwapChain() {
        swapChain = skf_swapchain_create(SceneKitRuntime.shared.engine, Unmanaged.passUnretained(layer).toOpaque())
    }

    func attach(_ newLink: CADisplayLink?) {
        link?.invalidate()
        link = newLink
        linkFps = nil
        scene?.resumeDisplay()
        updatePlayback()
        newLink?.add(to: .current, forMode: .common)
    }

    func resize(width: Int, height: Int) {
        size = (width, height)
        updatePlayback()
        layer.drawableSize = CGSize(width: width, height: height)
        scene?.stage.isStale = true
    }

    func close() {
        attach(nil)
        scene = nil
        guard let swapChain else { return }
        let engine = SceneKitRuntime.shared.engine
        skf_engine_flush_and_wait(engine)
        skf_swapchain_destroy(engine, swapChain)
        self.swapChain = nil
    }

    @objc func step(_ link: CADisplayLink) {
        guard let scene, let swapChain, size.width > 0, size.height > 0 else { return }
        if scene.targetFps != linkFps {
            linkFps = scene.targetFps
            link.preferredFrameRateRange = linkFps.map { CAFrameRateRange(minimum: Float($0), maximum: Float($0), preferred: Float($0)) } ?? .default
        }
        scene.advance(to: link.targetTimestamp)
        scene.draw(into: swapChain, width: size.width, height: size.height)
    }
}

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
            if scene !== oldValue { scene?.stage.isStale = true }
        }
    }

    private let runtime: SceneKitRuntime
    private var swapChain: OpaquePointer?
    private var displayLink: CADisplayLink?
    private var drawableSize = (width: 0, height: 0)

    #if os(macOS)
    private var metalLayer: CAMetalLayer { layer as! CAMetalLayer }
    override public func makeBackingLayer() -> CALayer { CAMetalLayer() }
    #else
    override public class var layerClass: AnyClass { CAMetalLayer.self }
    private var metalLayer: CAMetalLayer { layer as! CAMetalLayer }
    #endif

    public init(runtime: SceneKitRuntime = .shared) {
        self.runtime = runtime
        super.init(frame: .zero)
        #if os(macOS)
        wantsLayer = true
        #endif
        metalLayer.isOpaque = true
        swapChain = skf_swapchain_create(runtime.engine, Unmanaged.passUnretained(metalLayer).toOpaque())
    }

    required init?(coder: NSCoder) { nil }

    deinit {
        displayLink?.invalidate()
        if let swapChain {
            skf_engine_flush_and_wait(runtime.engine)
            skf_swapchain_destroy(runtime.engine, swapChain)
        }
    }

    #if os(macOS)
    override public func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        updateDisplayLink(isAttached: window != nil)
    }

    override public func layout() {
        super.layout()
        resizeDrawable(scale: window?.backingScaleFactor ?? 2)
    }
    #else
    override public func didMoveToWindow() {
        super.didMoveToWindow()
        updateDisplayLink(isAttached: window != nil)
    }

    override public func layoutSubviews() {
        super.layoutSubviews()
        resizeDrawable(scale: window?.screen.scale ?? 3)
    }
    #endif

    private func updateDisplayLink(isAttached: Bool) {
        displayLink?.invalidate()
        displayLink = nil
        guard isAttached else { return }
        #if os(macOS)
        let link = displayLink(target: self, selector: #selector(step))
        #else
        let link = CADisplayLink(target: self, selector: #selector(step))
        #endif
        link.add(to: .main, forMode: .common)
        displayLink = link
    }

    private func resizeDrawable(scale: CGFloat) {
        drawableSize = (Int(bounds.width * scale), Int(bounds.height * scale))
        metalLayer.contentsScale = scale
        metalLayer.drawableSize = CGSize(width: drawableSize.width, height: drawableSize.height)
        scene?.stage.isStale = true
    }

    @objc private func step(_ link: CADisplayLink) {
        guard let scene, let swapChain, drawableSize.width > 0, drawableSize.height > 0 else { return }
        scene.advance(to: link.targetTimestamp)
        scene.draw(into: swapChain, width: drawableSize.width, height: drawableSize.height)
    }
}

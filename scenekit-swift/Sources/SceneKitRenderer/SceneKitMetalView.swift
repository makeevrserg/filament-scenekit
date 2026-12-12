import QuartzCore

/// A native view that draws a ``SceneKitScene`` into a `CAMetalLayer` on the render lane.
public final class SceneKitMetalView: PlatformView {
    #if os(macOS)
    private static let fallbackScale: CGFloat = 2
    #else
    private static let fallbackScale: CGFloat = 3

    override public static var layerClass: AnyClass { CAMetalLayer.self }
    #endif

    /// The scene to draw, or `nil` to stop drawing.
    public var scene: SceneKitScene? {
        didSet {
            guard scene !== oldValue else {
                return
            }
            let core: SceneCore? = scene?.core
            onLane { $0.scene = core }
        }
    }

    public var isRenderVisible: Bool = true {
        didSet {
            guard oldValue != isRenderVisible else {
                return
            }
            let visible: Bool = isRenderVisible
            onLane { $0.visible = visible }
        }
    }

    public var pixelScale: CGFloat? {
        didSet {
            guard pixelScale != oldValue else {
                return
            }
            setNeedsLayoutForScale()
        }
    }

    private lazy var target: FrameTarget = .init(layer: metalLayer)

    private var metalLayer: CAMetalLayer {
        guard let backing = layer as? CAMetalLayer else {
            preconditionFailure("SceneKitMetalView must be backed by a CAMetalLayer")
        }
        return backing
    }

    /// Creates an empty view; assign ``scene`` to start drawing.
    public init() {
        super.init(frame: .zero)
        #if os(macOS)
        wantsLayer = true
        #endif
        metalLayer.isOpaque = true
        onLane { $0.createSwapChain() }
    }

    @available(*, unavailable)
    public required init?(coder _: NSCoder) { nil }

    #if os(macOS)
    override public func makeBackingLayer() -> CALayer { CAMetalLayer() }

    override public func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        let link: CADisplayLink? = window.map { _ in
            displayLink(target: target, selector: #selector(FrameTarget.step))
        }
        onLane { $0.attach(link) }
    }

    override public func layout() {
        super.layout()
        resizeDrawable(scale: pixelScale ?? window?.backingScaleFactor ?? Self.fallbackScale)
    }

    private func setNeedsLayoutForScale() { needsLayout = true }
    #else
    override public func didMoveToWindow() {
        super.didMoveToWindow()
        let link: CADisplayLink? = window.map { _ in
            CADisplayLink(target: target, selector: #selector(FrameTarget.step))
        }
        onLane { $0.attach(link) }
    }

    override public func layoutSubviews() {
        super.layoutSubviews()
        resizeDrawable(scale: pixelScale ?? window?.screen.scale ?? Self.fallbackScale)
    }

    private func setNeedsLayoutForScale() { setNeedsLayout() }
    #endif

    private func resizeDrawable(scale: CGFloat) {
        metalLayer.contentsScale = scale
        let width: Int = .init(bounds.width * scale)
        let height: Int = .init(bounds.height * scale)
        onLane { $0.resize(width: width, height: height) }
    }

    private func onLane(_ block: @escaping (FrameTarget) -> Void) {
        let frameTarget: FrameTarget = target
        RenderLane.shared.post { block(frameTarget) }
    }

    deinit {
        onLane { $0.close() }
    }
}

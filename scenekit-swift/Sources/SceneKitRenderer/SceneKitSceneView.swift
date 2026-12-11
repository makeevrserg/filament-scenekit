import SwiftUI

public struct SceneKitSceneView: View {
    @Environment(\.scenePhase) private var phase
    @State private var appeared = false
    @State private var inViewport = true
    private let scene: SceneKitScene?
    private let isVisible: Bool

    public init(scene: SceneKitScene?, isVisible: Bool = true) {
        self.scene = scene
        self.isVisible = isVisible
    }

    public var body: some View {
        let surface = SceneSurface(scene: scene, visible: appeared && isVisible && inViewport && phase != .background)
        Group {
            if #available(iOS 18, macOS 15, *) {
                surface.onScrollVisibilityChange(threshold: 0.001) { inViewport = $0 }
            } else {
                surface
            }
        }
        .onAppear { appeared = true }
        .onDisappear { appeared = false }
    }
}

#if os(macOS)
private struct SceneSurface: NSViewRepresentable {
    let scene: SceneKitScene?

    let visible: Bool

    func makeNSView(context: Context) -> SceneKitMetalView { SceneKitMetalView() }

    func updateNSView(_ view: SceneKitMetalView, context: Context) {
        view.isRenderVisible = visible
        view.scene = scene
    }
}
#else
private struct SceneSurface: UIViewRepresentable {
    let scene: SceneKitScene?

    let visible: Bool

    func makeUIView(context: Context) -> SceneKitMetalView { SceneKitMetalView() }

    func updateUIView(_ view: SceneKitMetalView, context: Context) {
        view.isRenderVisible = visible
        view.scene = scene
    }
}
#endif

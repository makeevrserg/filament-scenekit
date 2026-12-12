import SwiftUI

#if os(macOS)
extension SceneSurface: NSViewRepresentable {
    internal func makeNSView(context _: Context) -> SceneKitMetalView { SceneKitMetalView() }

    internal func updateNSView(_ view: SceneKitMetalView, context _: Context) {
        view.pixelScale = pixelScale
        view.isRenderVisible = visible
        view.scene = scene
    }
}
#else
extension SceneSurface: UIViewRepresentable {
    internal func makeUIView(context _: Context) -> SceneKitMetalView { SceneKitMetalView() }

    internal func updateUIView(_ view: SceneKitMetalView, context _: Context) {
        view.pixelScale = pixelScale
        view.isRenderVisible = visible
        view.scene = scene
    }
}
#endif

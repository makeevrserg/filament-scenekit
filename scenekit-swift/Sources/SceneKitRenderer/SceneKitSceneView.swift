import SwiftUI

#if os(macOS)
public struct SceneKitSceneView: NSViewRepresentable {
    private let scene: SceneKitScene?

    public init(scene: SceneKitScene?) {
        self.scene = scene
    }

    public func makeNSView(context: Context) -> SceneKitMetalView { SceneKitMetalView() }

    public func updateNSView(_ view: SceneKitMetalView, context: Context) {
        view.scene = scene
    }
}
#else
public struct SceneKitSceneView: UIViewRepresentable {
    private let scene: SceneKitScene?

    public init(scene: SceneKitScene?) {
        self.scene = scene
    }

    public func makeUIView(context: Context) -> SceneKitMetalView { SceneKitMetalView() }

    public func updateUIView(_ view: SceneKitMetalView, context: Context) {
        view.scene = scene
    }
}
#endif

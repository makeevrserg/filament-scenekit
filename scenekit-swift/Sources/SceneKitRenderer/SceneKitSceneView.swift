import SwiftUI

/// A SwiftUI view that renders a ``SceneKitScene`` with Filament.
public struct SceneKitSceneView: View {
    private static let visibilityThreshold: Double = 0.001

    @Environment(\.scenePhase)
    private var phase: ScenePhase
    @State private var appeared: Bool = false
    @State private var inViewport: Bool = true
    private let scene: SceneKitScene?
    private let isVisible: Bool
    private let pixelScale: CGFloat?

    public var body: some View {
        let visible: Bool = appeared && isVisible && inViewport && phase != .background
        let surface: SceneSurface = .init(scene: scene, visible: visible, pixelScale: pixelScale)
        Group {
            if #available(iOS 18, macOS 15, *) {
                surface.onScrollVisibilityChange(threshold: Self.visibilityThreshold) { inViewport = $0 }
            } else {
                surface
            }
        }
        .onAppear { appeared = true }
        .onDisappear { appeared = false }
    }

    /// Creates a view that shows `scene`, or an empty surface when it is `nil`.
    public init(scene: SceneKitScene?, isVisible: Bool = true, pixelScale: CGFloat? = nil) {
        self.scene = scene
        self.isVisible = isVisible
        self.pixelScale = pixelScale
    }
}

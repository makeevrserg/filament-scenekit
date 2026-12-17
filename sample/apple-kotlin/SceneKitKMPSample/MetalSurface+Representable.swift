import SceneKitKMP
import SwiftUI

#if os(macOS)
extension MetalSurface: NSViewRepresentable {
    internal func makeCoordinator() -> SceneKitMetalView {
        let view: SceneKitMetalView = module.metalViewFactory.invoke()
        if let scenePath { view.load(path: scenePath) }
        return view
    }

    internal func makeNSView(context: Context) -> NSView { context.coordinator.view }

    internal func updateNSView(_: NSView, context: Context) {
        context.coordinator.isRenderVisible = isRenderVisible
        context.coordinator.pixelScale = pixelScale.map(KotlinDouble.init(double:))
    }
}
#else
extension MetalSurface: UIViewRepresentable {
    internal func makeCoordinator() -> SceneKitMetalView {
        let view: SceneKitMetalView = module.metalViewFactory.invoke()
        if let scenePath { view.load(path: scenePath) }
        return view
    }

    internal func makeUIView(context: Context) -> UIView { context.coordinator.view }

    internal func updateUIView(_: UIView, context: Context) {
        context.coordinator.isRenderVisible = isRenderVisible
        context.coordinator.pixelScale = pixelScale.map(KotlinDouble.init(double:))
    }
}
#endif

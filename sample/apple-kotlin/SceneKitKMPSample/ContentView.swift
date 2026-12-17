import SceneKitKMP
import SwiftUI

internal struct ContentView: View {
    private static let scaleOptions: [Double] = [lowScale, mediumScale, highScale]
    private static let lowScale: Double = 1
    private static let mediumScale: Double = 2
    private static let highScale: Double = 3

    internal let module: SceneKitUiModule
    private let scenes: [BundledScene] = BundledScene.all()
    @State private var isRenderVisible: Bool = true
    @State private var pixelScale: Double?

    internal var body: some View {
        ZStack(alignment: .top) {
            MetalSurface(module: module, scenePath: scenes.first?.path, isRenderVisible: isRenderVisible, pixelScale: pixelScale)
                .ignoresSafeArea()
            VStack {
                Toggle("Render visible", isOn: $isRenderVisible)
                    .fixedSize()
                Picker("Pixel scale", selection: $pixelScale) {
                    Text("Auto").tag(Double?.none)
                    ForEach(Self.scaleOptions, id: \.self) { scale in
                        Text("\(scale.formatted())x").tag(Optional(scale))
                    }
                }
                .pickerStyle(.segmented)
                .fixedSize()
                if scenes.isEmpty {
                    Text("No bundled scene: copy a .sks to Scenes/").font(.caption)
                }
                ForEach(scenes) { scene in
                    Text("\(scene.name), \(scene.byteCount.formatted(.byteCount(style: .file)))")
                        .font(.caption)
                }
            }
            .padding()
            .background(.regularMaterial)
            .padding()
        }
    }
}

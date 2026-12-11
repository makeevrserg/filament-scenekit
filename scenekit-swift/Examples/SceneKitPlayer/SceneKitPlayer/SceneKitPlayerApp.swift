import SceneKitRenderer
import SwiftUI

@main
struct SceneKitPlayerApp: App {
    var body: some Scene {
        WindowGroup {
            PlayerView()
        }
    }
}

struct PlayerView: View {
    private let folders = sceneFolders()
    @State private var selected: URL?
    @State private var scene: SceneKitScene?
    @State private var failure: String?
    @State private var targetFps: Int?

    var body: some View {
        ZStack(alignment: .top) {
            SceneKitSceneView(scene: scene).ignoresSafeArea()
            VStack {
                Picker("Scene", selection: $selected) {
                    ForEach(folders, id: \.self) { Text($0.lastPathComponent).tag(Optional($0)) }
                }
                .pickerStyle(.menu)
                .fixedSize()
                Picker("FPS", selection: $targetFps) {
                    Text("Display rate").tag(Int?.none)
                    ForEach([60, 30, 15], id: \.self) { Text("\($0) fps").tag(Optional($0)) }
                }
                .pickerStyle(.menu)
                .fixedSize()
                if let failure { Text(failure).foregroundStyle(.red) }
                if folders.isEmpty { Text("No scenes: set SCENEKIT_SCENES or add Scenes/").foregroundStyle(.white) }
            }
            .padding()
        }
        .task(id: selected) { await load(selected) }
        .onChange(of: targetFps) { _, fps in scene?.targetFps = fps }
        .onAppear { selected = folders.first }
    }

    private func load(_ folder: URL?) async {
        scene = nil
        failure = nil
        guard let folder else { return }
        do {
            let loaded = try await SceneKitScene(folder: folder)
            guard !Task.isCancelled else { return }
            loaded.targetFps = targetFps
            loaded.play()
            scene = loaded
        } catch {
            guard !Task.isCancelled else { return }
            failure = "\(error)"
        }
    }
}

private func sceneFolders() -> [URL] {
    var roots: [URL] = []
    if let path = ProcessInfo.processInfo.environment["SCENEKIT_SCENES"] { roots.append(URL(fileURLWithPath: path)) }
    if let bundled = Bundle.main.url(forResource: "Scenes", withExtension: nil) { roots.append(bundled) }
    let manager = FileManager.default
    return roots.flatMap { root in
        ((try? manager.contentsOfDirectory(at: root, includingPropertiesForKeys: nil)) ?? [])
            .filter { manager.fileExists(atPath: $0.appendingPathComponent("manifest.json").path) || manager.fileExists(atPath: $0.appendingPathComponent("packed/manifest.json").path) }
            .sorted { $0.lastPathComponent < $1.lastPathComponent }
    }
}

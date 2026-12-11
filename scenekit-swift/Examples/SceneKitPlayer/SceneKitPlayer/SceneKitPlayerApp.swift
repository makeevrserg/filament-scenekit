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

    var body: some View {
        ZStack(alignment: .top) {
            SceneKitSceneView(scene: scene).ignoresSafeArea()
            VStack {
                Picker("Scene", selection: $selected) {
                    ForEach(folders, id: \.self) { Text($0.lastPathComponent).tag(Optional($0)) }
                }
                .pickerStyle(.menu)
                .fixedSize()
                if let failure { Text(failure).foregroundStyle(.red) }
                if folders.isEmpty { Text("No scenes: set SCENEKIT_SCENES or add Scenes/").foregroundStyle(.white) }
            }
            .padding()
        }
        .onChange(of: selected) { _, folder in load(folder) }
        .onAppear { selected = folders.first }
    }

    private func load(_ folder: URL?) {
        scene = nil
        failure = nil
        guard let folder else { return }
        do {
            let loaded = try SceneKitScene(folder: folder)
            loaded.play()
            scene = loaded
        } catch {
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

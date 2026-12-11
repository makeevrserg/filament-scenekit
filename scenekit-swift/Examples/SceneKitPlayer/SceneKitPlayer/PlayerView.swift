import SceneKitRenderer
import SwiftUI

internal struct PlayerView: View {
    private static let fpsOptions: [Int] = [highFps, mediumFps, lowFps]
    private static let highFps: Int = 60
    private static let mediumFps: Int = 30
    private static let lowFps: Int = 15
    private static let manifestPaths: [String] = ["manifest.json", "packed/manifest.json"]

    private let folders: [URL] = Self.sceneFolders()
    @State private var selected: URL?
    @State private var scene: SceneKitScene?
    @State private var failure: String?
    @State private var targetFps: Int?

    internal var body: some View {
        ZStack(alignment: .top) {
            SceneKitSceneView(scene: scene).ignoresSafeArea()
            VStack {
                Picker("Scene", selection: $selected) {
                    ForEach(folders, id: \.self) { folder in
                        Text(folder.lastPathComponent).tag(Optional(folder))
                    }
                }
                .pickerStyle(.menu)
                .fixedSize()
                Picker("FPS", selection: $targetFps) {
                    Text("Display rate").tag(Int?.none)
                    ForEach(Self.fpsOptions, id: \.self) { fps in
                        Text("\(fps) fps").tag(Optional(fps))
                    }
                }
                .pickerStyle(.menu)
                .fixedSize()
                if let failure {
                    Text(failure).foregroundStyle(.red)
                }
                if folders.isEmpty {
                    Text("No scenes: set SCENEKIT_SCENES or add Scenes/").foregroundStyle(.white)
                }
            }
            .padding()
        }
        .task(id: selected) { await load(selected) }
        .onChange(of: targetFps) { _, fps in scene?.targetFps = fps }
        .onAppear { selected = folders.first }
    }

    private static func sceneFolders() -> [URL] {
        var roots: [URL] = []
        if let path = ProcessInfo.processInfo.environment["SCENEKIT_SCENES"] {
            roots.append(URL(fileURLWithPath: path))
        }
        if let bundled = Bundle.main.url(forResource: "Scenes", withExtension: nil) {
            roots.append(bundled)
        }
        let manager: FileManager = .default
        return roots.flatMap { root in
            ((try? manager.contentsOfDirectory(at: root, includingPropertiesForKeys: nil)) ?? [])
                .filter { folder in
                    manifestPaths.contains { manager.fileExists(atPath: folder.appendingPathComponent($0).path) }
                }
                .sorted { $0.lastPathComponent < $1.lastPathComponent }
        }
    }

    private func load(_ folder: URL?) async {
        scene = nil
        failure = nil
        guard let folder else {
            return
        }
        do {
            let loaded: SceneKitScene = try await SceneKitScene(folder: folder)
            guard !Task.isCancelled else {
                return
            }
            loaded.targetFps = targetFps
            loaded.play()
            scene = loaded
        } catch {
            guard !Task.isCancelled else {
                return
            }
            failure = "\(error)"
        }
    }
}

import SceneKitRenderer
import SwiftUI

@MainActor
func makeBackend() -> BenchBackend { SceneKitBackend() }

@MainActor
final class SceneKitBackend: BenchBackend {
    let library = "scenekit"
    private var scene: SceneKitScene?

    var fps = 60 {
        didSet { scene?.targetFps = fps }
    }
    var pixelScale: CGFloat?

    func load(_ name: String) async throws {
        guard let root = Bundle.main.url(forResource: "Scenes", withExtension: nil) else {
            throw BenchError(description: "Scenes folder is not in the app bundle")
        }
        let loaded = try await SceneKitScene(folder: root.appendingPathComponent(name))
        loaded.targetFps = fps
        scene?.pause()
        scene = loaded
    }

    func surface() -> AnyView {
        guard let scene else {
            return AnyView(Color.black)
        }
        return AnyView(SceneKitSceneView(scene: scene, pixelScale: pixelScale))
    }

    func play() { scene?.play() }

    func stop() { scene?.pause() }

    func set(_ name: String, _ value: BenchValue) throws {
        switch value {
        case .bool(let flag): scene?.setBinding(name, .bool(flag))
        case .number(let number): scene?.setBinding(name, .number(number))
        case .text(let text): scene?.setBinding(name, .text(text))
        }
    }

    func fire(_ name: String) throws { scene?.fire(name) }

    func step(_ seconds: Double) async { await scene?.step(seconds: Float(seconds)) }

    func counters() async -> BenchCounters {
        guard let scene else {
            return BenchCounters()
        }
        let stats = await SceneKitFrameStats(scene: scene)
        return BenchCounters(tickMs: Double(stats.tickNanos) / 1e6, droppedByGpu: stats.framesDroppedByGpu)
    }
}

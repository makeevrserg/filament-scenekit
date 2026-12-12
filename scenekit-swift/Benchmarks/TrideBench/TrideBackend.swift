import SwiftUI
import TrideCore
@_spi(TrideTesting) import TrideKit

@MainActor
func makeBackend() -> BenchBackend { TrideBackend() }

@MainActor
final class TrideBackend: BenchBackend {
    let library = "tride"
    var fps = 60
    var pixelScale: CGFloat?
    private var scene: TrideKitScene?

    func load(_ name: String) async throws {
        guard let url = Bundle.main.url(forResource: name, withExtension: "trd") else {
            throw BenchError(description: "\(name).trd is not in the app bundle")
        }
        let data = try await Task.detached { try Data(contentsOf: url) }.value
        let loaded = try await TrideKitScene.load(data)
        scene?.pause()
        scene = loaded
    }

    func surface() -> AnyView {
        guard let scene else {
            return AnyView(Color.black)
        }
        return AnyView(
            TrideSceneView(
                scene: scene,
                renderPolicy: .continuous,
                pixelScale: pixelScale,
                preferredFPS: fps,
                handlesTouches: false,
                onError: { print("tride view error: \($0)") }
            )
        )
    }

    func play() { scene?.play() }

    func stop() { scene?.pause() }

    func set(_ name: String, _ value: BenchValue) throws {
        switch value {
        case .bool(let flag): try scene?.setBinding(name, .bool(value: flag))
        case .number(let number): try scene?.setBinding(name, .number(value: number))
        case .text(let text): try scene?.setBinding(name, .string(value: text))
        }
    }

    func fire(_ name: String) throws { try scene?.trigger(name) }

    func step(_ seconds: Double) async { scene?.tickOnce(dtMs: Float(seconds * 1000)) }

    func counters() async -> BenchCounters {
        guard let scene else {
            return BenchCounters()
        }
        let stats = scene.frameStats()
        return BenchCounters(
            tickMs: scene.preparationReport()["queueTickMs"],
            droppedByGpu: stats?.framesDroppedByGpu,
            stepsLate: stats?.stepsLate
        )
    }
}

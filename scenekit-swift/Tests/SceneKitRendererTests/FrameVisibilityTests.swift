import Dispatch
import QuartzCore
@testable import SceneKitRenderer
import XCTest

#if os(macOS)
import AppKit
#endif

internal final class FrameVisibilityTests: XCTestCase {
    @MainActor
    internal func testHiddenTargetPausesAndCanResume() async throws {
        let folder: URL = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: false)
        defer { try? FileManager.default.removeItem(at: folder) }
        try Data("{}".utf8).write(to: folder.appendingPathComponent("manifest.json"))
        let scene: SceneKitScene = try await .init(folder: folder)
        let core: SceneCore = scene.core
        let target: FrameTarget = .init(layer: CAMetalLayer())
        #if os(macOS)
        guard let screen = NSScreen.main else { throw XCTSkip("No screen for a display link") }
        let link: CADisplayLink = screen.displayLink(target: target, selector: #selector(FrameTarget.hop))
        #else
        let link: CADisplayLink = .init(target: target, selector: #selector(FrameTarget.hop))
        #endif
        await RenderLane.shared.run {
            target.scene = core
            target.attach(link)
        }
        await settle()
        XCTAssertTrue(link.isPaused)
        await RenderLane.shared.run { target.resize(width: 32, height: 32) }
        await settle()
        XCTAssertFalse(link.isPaused)
        await RenderLane.shared.run {
            core.isPlaying = true
            core.advance(to: 10)
            target.visible = false
        }
        await settle()
        XCTAssertTrue(link.isPaused)
        await RenderLane.shared.run {
            core.stage.isStale = false
            target.visible = true
        }
        await settle()
        XCTAssertFalse(link.isPaused)
        await RenderLane.shared.run {
            XCTAssertTrue(core.stage.isStale)
            XCTAssertEqual(core.advance(to: 15), 1.0 / 60, accuracy: 0.00001)
            XCTAssertEqual(core.advance(to: 15.04), 0.04, accuracy: 0.00001)
            target.close()
        }
        withExtendedLifetime(scene) { _ = $0 }
    }

    @MainActor
    private func settle() async {
        await withCheckedContinuation { continuation in
            DispatchQueue.main.async { continuation.resume() }
        }
    }

    deinit {}
}

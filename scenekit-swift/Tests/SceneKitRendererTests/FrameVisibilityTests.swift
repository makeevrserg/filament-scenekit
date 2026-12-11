import QuartzCore
import XCTest
@testable import SceneKitRenderer

#if os(macOS)
import AppKit
#endif

final class FrameVisibilityTests: XCTestCase {
    @MainActor
    func testHiddenTargetPausesAndCanResume() async throws {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: false)
        defer { try? FileManager.default.removeItem(at: folder) }
        try Data("{}".utf8).write(to: folder.appendingPathComponent("manifest.json"))
        let scene = try await SceneKitScene(folder: folder)
        let core = scene.core
        let target = FrameTarget(layer: CAMetalLayer())
        #if os(macOS)
        guard let screen = NSScreen.main else { throw XCTSkip("No screen for a display link") }
        let link = screen.displayLink(target: target, selector: #selector(FrameTarget.step))
        #else
        let link = CADisplayLink(target: target, selector: #selector(FrameTarget.step))
        #endif
        await RenderLane.shared.run {
            target.scene = core
            target.attach(link)
            XCTAssertTrue(link.isPaused)
            target.resize(width: 32, height: 32)
            XCTAssertFalse(link.isPaused)
            core.isPlaying = true
            core.advance(to: 10)
            target.visible = false
            XCTAssertTrue(link.isPaused)
            core.stage.isStale = false
            target.visible = true
            XCTAssertFalse(link.isPaused)
            XCTAssertTrue(core.stage.isStale)
            XCTAssertEqual(core.advance(to: 15), 1.0 / 60, accuracy: 0.00001)
            XCTAssertEqual(core.advance(to: 15.04), 0.04, accuracy: 0.00001)
            target.close()
        }
        withExtendedLifetime(scene) {}
    }
}

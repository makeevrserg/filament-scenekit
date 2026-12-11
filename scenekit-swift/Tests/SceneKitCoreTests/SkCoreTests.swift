@testable import SceneKitCore
import XCTest

internal final class SkCoreTests: XCTestCase {
    internal func testSphereMesh() {
        let mesh: MeshData = sphereMesh(radius: 1, longitudeSegments: 8, latitudeSegments: 4, flipV: false)
        XCTAssertGreaterThan(mesh.vertexCount, 0)
        XCTAssertEqual(mesh.positions.count, Int(mesh.vertexCount) * 12)
    }

    internal func testEmptySceneTicks() throws {
        let core: SkCore = try SkCore.loadBytes(manifestJson: Data("{}".utf8), moduleColors: false)
        XCTAssertFalse(core.description().isEmpty)
        let first: FrameView = core.tick(dtSeconds: 1.0 / 60)
        let second: FrameView = core.tick(dtSeconds: 1.0 / 60)
        XCTAssertGreaterThan(first.messageLength, 0)
        XCTAssertGreaterThanOrEqual(second.revision, first.revision)
    }

    internal func testInvalidJsonThrows() {
        XCTAssertThrowsError(try SkCore.loadBytes(manifestJson: Data("not json".utf8), moduleColors: false))
    }

    deinit {}
}

import XCTest
@testable import SceneKitCore

final class SkCoreTests: XCTestCase {
    func testSphereMesh() {
        let mesh = sphereMesh(radius: 1, longitudeSegments: 8, latitudeSegments: 4, flipV: false)
        XCTAssertGreaterThan(mesh.vertexCount, 0)
        XCTAssertEqual(mesh.positions.count, Int(mesh.vertexCount) * 12)
    }

    func testEmptySceneTicks() throws {
        let core = try SkCore.loadBytes(manifestJson: Data("{}".utf8), moduleColors: false)
        XCTAssertFalse(core.description().isEmpty)
        let first = core.tick(dtSeconds: 1.0 / 60)
        let second = core.tick(dtSeconds: 1.0 / 60)
        XCTAssertGreaterThan(first.messageLength, 0)
        XCTAssertGreaterThanOrEqual(second.revision, first.revision)
    }

    func testInvalidJsonThrows() {
        XCTAssertThrowsError(try SkCore.loadBytes(manifestJson: Data("not json".utf8), moduleColors: false))
    }
}

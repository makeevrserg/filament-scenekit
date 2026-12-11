@testable import SceneKitRenderer
import XCTest

internal final class RenderLaneTests: XCTestCase {
    internal func testRunsBlocksInOrderOnTheLaneThread() async {
        let lane: RenderLane = .shared
        var order: [Int] = []
        for value in 0..<100 {
            lane.post { order.append(value) }
        }
        let name: String? = await lane.run { Thread.current.name }
        let seen: [Int] = await lane.run { order }
        XCTAssertEqual(name, "scenekit-render")
        XCTAssertEqual(seen, Array(0..<100))
    }

    internal func testDrainsAutoreleasedObjectsAfterEachBlock() async {
        weak var probe: NSObject?
        await RenderLane.shared.run {
            let object: NSObject = .init()
            probe = object
            _ = Unmanaged.passUnretained(object).retain().autorelease()
        }
        let survivor: NSObject? = await RenderLane.shared.run { probe }
        XCTAssertNil(survivor)
    }

    deinit {}
}

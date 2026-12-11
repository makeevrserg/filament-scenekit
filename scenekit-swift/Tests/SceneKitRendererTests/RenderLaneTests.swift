import XCTest
@testable import SceneKitRenderer

final class RenderLaneTests: XCTestCase {
    func testRunsBlocksInOrderOnTheLaneThread() async {
        let lane = RenderLane.shared
        var order: [Int] = []
        for value in 0..<100 { lane.post { order.append(value) } }
        let name = await lane.run { Thread.current.name }
        let seen = await lane.run { order }
        XCTAssertEqual(name, "scenekit-render")
        XCTAssertEqual(seen, Array(0..<100))
    }

    func testDrainsAutoreleasedObjectsAfterEachBlock() async {
        weak var probe: NSObject?
        await RenderLane.shared.run {
            let object = NSObject()
            probe = object
            _ = Unmanaged.passUnretained(object).retain().autorelease()
        }
        await RenderLane.shared.run {}
        XCTAssertNil(probe)
    }
}

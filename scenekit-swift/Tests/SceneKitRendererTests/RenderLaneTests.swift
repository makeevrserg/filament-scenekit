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
}

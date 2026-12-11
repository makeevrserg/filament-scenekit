@testable import SceneKitRenderer
import XCTest

internal final class RgbaImageTests: XCTestCase {
    internal func testReadsFirstUncompressedLevel() {
        var data: Data = .init(Ktx2.identifier)
        data.count = 104
        data[20] = 1
        data[24] = 1
        data[80] = 104
        data[88] = 4
        let pixel: Data = .init([12, 34, 56, 255])
        data.append(pixel)

        XCTAssertEqual(RgbaImage.baked(data, width: 1, height: 1), pixel)
        XCTAssertNil(RgbaImage.baked(data, width: 1, height: 2))
    }

    deinit {}
}

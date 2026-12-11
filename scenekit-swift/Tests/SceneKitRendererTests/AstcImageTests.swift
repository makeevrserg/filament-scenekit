import XCTest
@testable import SceneKitRenderer

final class AstcImageTests: XCTestCase {
    private func ktx2(width: Int, height: Int, levels: Int, format: Int32 = 158) -> Data {
        var header = Data(ktx2Identifier)
        header.count = 80
        func put(_ value: Int32, at offset: Int) {
            withUnsafeBytes(of: value.littleEndian) { header.replaceSubrange(offset..<offset + 4, with: $0) }
        }
        put(format, at: 12)
        put(Int32(width), at: 20)
        put(Int32(height), at: 24)
        put(1, at: 36)
        put(Int32(levels), at: 40)
        var index = Data()
        var payload = Data()
        let dataStart = 80 + levels * 24
        for level in 0..<levels {
            let blocks = ((levelSize(width, level) + 3) / 4) * ((levelSize(height, level) + 3) / 4)
            let length = blocks * 16
            for value in [Int64(dataStart + payload.count), Int64(length), Int64(length)] {
                withUnsafeBytes(of: value.littleEndian) { index.append(contentsOf: $0) }
            }
            payload.append(Data(repeating: UInt8(level), count: length))
        }
        return header + index + payload
    }

    func testReadsFullMipChain() throws {
        let image = try XCTUnwrap(readAstcImage(ktx2(width: 8, height: 8, levels: 4), width: 8, height: 8, isSrgb: true))
        XCTAssertEqual(image.levels.map(\.count), [64, 16, 16, 16])
        XCTAssertEqual(image.levels[2].first, 2)
    }

    func testRejectsWrongMipCount() {
        XCTAssertNil(readAstcImage(ktx2(width: 8, height: 8, levels: 3), width: 8, height: 8, isSrgb: true))
    }

    func testRejectsWrongColorSpace() {
        XCTAssertNil(readAstcImage(ktx2(width: 8, height: 8, levels: 4), width: 8, height: 8, isSrgb: false))
    }
}

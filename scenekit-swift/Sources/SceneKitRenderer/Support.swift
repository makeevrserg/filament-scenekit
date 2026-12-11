import Foundation

public struct SceneFolder {
    public let url: URL

    public init(url: URL) {
        self.url = url
    }

    var name: String { url.lastPathComponent }

    func data(_ path: String) -> Data? {
        try? Data(contentsOf: url.appendingPathComponent(path), options: .mappedIfSafe)
    }

    func exists(_ path: String) -> Bool {
        FileManager.default.fileExists(atPath: url.appendingPathComponent(path).path)
    }
}

public enum BindingSpec: Equatable {
    case number(name: String, initial: Double, min: Double, max: Double)
    case bool(name: String, initial: Bool)
    case choice(name: String, initial: String, options: [String])
    case trigger(name: String)

    public var name: String {
        switch self {
        case let .number(name, _, _, _), let .bool(name, _), let .choice(name, _, _), let .trigger(name): name
        }
    }
}

public enum BindingValue: Equatable {
    case number(Double)
    case bool(Bool)
    case text(String)
}

extension Data {
    func floats() -> [Float] {
        withUnsafeBytes { raw in (0..<raw.count / 4).map { raw.loadUnaligned(fromByteOffset: $0 * 4, as: Float.self) } }
    }

    func uint32s() -> [UInt32] {
        withUnsafeBytes { raw in (0..<raw.count / 4).map { raw.loadUnaligned(fromByteOffset: $0 * 4, as: UInt32.self) } }
    }

    func int32(at offset: Int) -> Int32 {
        withUnsafeBytes { $0.loadUnaligned(fromByteOffset: offset, as: Int32.self) }
    }

    func int64(at offset: Int) -> Int64 {
        withUnsafeBytes { $0.loadUnaligned(fromByteOffset: offset, as: Int64.self) }
    }

    func float(at offset: Int) -> Float {
        withUnsafeBytes { $0.loadUnaligned(fromByteOffset: offset, as: Float.self) }
    }

    func region(_ offset: Int, _ length: Int) -> Data? {
        guard offset >= 0, length >= 0, offset + length <= count else { return nil }
        return subdata(in: startIndex + offset..<startIndex + offset + length)
    }
}

extension Array where Element == Float {
    var bytes: Data { withUnsafeBufferPointer { Data(buffer: $0) } }
}

let ktx2Identifier: [UInt8] = [0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A]

func isKtx2(_ data: Data) -> Bool {
    data.count >= ktx2Identifier.count && data.prefix(ktx2Identifier.count).elementsEqual(ktx2Identifier)
}

struct AstcImage {
    let levels: [Data]
}

func levelSize(_ size: Int, _ level: Int) -> Int { max(1, size >> level) }

func readAstcImage(_ ktx: Data, width: Int, height: Int, isSrgb: Bool) -> AstcImage? {
    let levelIndexAt = 80
    guard ktx.count >= levelIndexAt, isKtx2(ktx) else { return nil }
    let levelCount = Int(ktx.int32(at: 40))
    let expectedLevels = Int.bitWidth - max(width, height).leadingZeroBitCount
    let isExpected = ktx.int32(at: 12) == (isSrgb ? 158 : 157) &&
        Int(ktx.int32(at: 20)) == width &&
        Int(ktx.int32(at: 24)) == height &&
        ktx.int32(at: 28) == 0 &&
        ktx.int32(at: 32) <= 1 &&
        ktx.int32(at: 36) == 1 &&
        ktx.int32(at: 44) == 0 &&
        levelCount == expectedLevels &&
        ktx.count >= levelIndexAt + levelCount * 24
    guard isExpected else { return nil }
    var levels: [Data] = []
    for level in 0..<levelCount {
        let entry = levelIndexAt + level * 24
        let offset = Int(ktx.int64(at: entry))
        let length = Int(ktx.int64(at: entry + 8))
        let columns = (levelSize(width, level) + 3) / 4
        let rows = (levelSize(height, level) + 3) / 4
        guard length == columns * rows * 16, let bytes = ktx.region(offset, length) else { return nil }
        levels.append(bytes)
    }
    return AstcImage(levels: levels)
}

extension Sceneapi_V1_DatablockDesc {
    var hasProcedural: Bool {
        if case .procedural = source { return true }
        return false
    }
}

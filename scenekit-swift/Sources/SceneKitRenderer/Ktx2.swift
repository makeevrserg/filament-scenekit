import Foundation

internal enum Ktx2 {
    internal static let identifier: [UInt8] = "\u{AB}KTX 20\u{BB}\r\n\u{1A}\n".unicodeScalars.map { UInt8($0.value) }
    internal static let vkFormatOffset: Int = 12
    internal static let pixelWidthOffset: Int = 20
    internal static let pixelHeightOffset: Int = 24
    internal static let pixelDepthOffset: Int = 28
    internal static let layerCountOffset: Int = 32
    internal static let faceCountOffset: Int = 36
    internal static let levelCountOffset: Int = 40
    internal static let supercompressionOffset: Int = 44
    internal static let levelIndexOffset: Int = 80
    internal static let levelIndexEntrySize: Int = 24
    internal static let levelLengthOffset: Int = 8
    internal static let astc4x4UnormFormat: Int32 = 157
    internal static let astc4x4SrgbFormat: Int32 = 158
    internal static let astcBlockSide: Int = 4
    internal static let astcBlockBytes: Int = 16

    internal static func isKtx2(_ data: Data) -> Bool {
        data.count >= identifier.count && data.prefix(identifier.count).elementsEqual(identifier)
    }

    internal static func levelSize(_ size: Int, _ level: Int) -> Int {
        max(1, size >> level)
    }

    internal static func astcBlocks(_ size: Int, _ level: Int) -> Int {
        (levelSize(size, level) + astcBlockSide - 1) / astcBlockSide
    }
}

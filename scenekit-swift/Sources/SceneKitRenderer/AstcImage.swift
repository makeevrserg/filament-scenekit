import Foundation

internal struct AstcImage {
    internal let levels: [Data]

    internal init?(ktx: Data, width: Int, height: Int, isSrgb: Bool) {
        guard ktx.count >= Ktx2.levelIndexOffset, Ktx2.isKtx2(ktx) else {
            return nil
        }
        let levelCount: Int = .init(ktx.int32(at: Ktx2.levelCountOffset))
        let expectedLevels: Int = Int.bitWidth - max(width, height).leadingZeroBitCount
        let format: Int32 = isSrgb ? Ktx2.astc4x4SrgbFormat : Ktx2.astc4x4UnormFormat
        let isExpected: Bool = ktx.int32(at: Ktx2.vkFormatOffset) == format &&
            Int(ktx.int32(at: Ktx2.pixelWidthOffset)) == width &&
            Int(ktx.int32(at: Ktx2.pixelHeightOffset)) == height &&
            ktx.int32(at: Ktx2.pixelDepthOffset) == 0 &&
            ktx.int32(at: Ktx2.layerCountOffset) <= 1 &&
            ktx.int32(at: Ktx2.faceCountOffset) == 1 &&
            ktx.int32(at: Ktx2.supercompressionOffset) == 0 &&
            levelCount == expectedLevels &&
            ktx.count >= Ktx2.levelIndexOffset + levelCount * Ktx2.levelIndexEntrySize
        guard isExpected else {
            return nil
        }
        var chain: [Data] = []
        for level in 0..<levelCount {
            let entry: Int = Ktx2.levelIndexOffset + level * Ktx2.levelIndexEntrySize
            let offset: Int = .init(ktx.int64(at: entry))
            let length: Int = .init(ktx.int64(at: entry + Ktx2.levelLengthOffset))
            let blocks: Int = Ktx2.astcBlocks(width, level) * Ktx2.astcBlocks(height, level)
            guard length == blocks * Ktx2.astcBlockBytes, let bytes = ktx.region(offset, length) else {
                return nil
            }
            chain.append(bytes)
        }
        levels = chain
    }
}

package ru.astrainteractive.scenekit.core.util

private val IDENTIFIER = byteArrayOf(
    0xAB.toByte(),
    0x4B,
    0x54,
    0x58,
    0x20,
    0x32,
    0x30,
    0xBB.toByte(),
    0x0D,
    0x0A,
    0x1A,
    0x0A,
)
private const val VK_FORMAT_OFFSET = 12
private const val PIXEL_WIDTH_OFFSET = 20
private const val PIXEL_HEIGHT_OFFSET = 24
private const val PIXEL_DEPTH_OFFSET = 28
private const val LAYER_COUNT_OFFSET = 32
private const val FACE_COUNT_OFFSET = 36
private const val LEVEL_COUNT_OFFSET = 40
private const val SUPERCOMPRESSION_OFFSET = 44
private const val LEVEL_INDEX_OFFSET = 80
private const val LEVEL_INDEX_ENTRY_SIZE = 24
private const val LEVEL_LENGTH_OFFSET = 8
private const val ASTC_4X4_UNORM_FORMAT = 157
private const val ASTC_4X4_SRGB_FORMAT = 158
private const val ASTC_BLOCK_SIDE = 4
private const val ASTC_BLOCK_BYTES = 16
private const val RGBA_BYTES = 4

private fun isKtx2(data: ByteArray): Boolean {
    val isLongEnough = data.size >= IDENTIFIER.size
    return isLongEnough && IDENTIFIER.indices.all { index -> data[index] == IDENTIFIER[index] }
}

internal fun computeLevelSize(size: Int, level: Int): Int = maxOf(1, size shr level)

private fun computeAstcBlocks(size: Int, level: Int): Int {
    return (computeLevelSize(size, level) + ASTC_BLOCK_SIDE - 1) / ASTC_BLOCK_SIDE
}

internal fun readAstcLevels(ktx: ByteArray, width: Int, height: Int, isSrgb: Boolean): List<ByteArray>? {
    if (ktx.size < LEVEL_INDEX_OFFSET || !isKtx2(ktx)) return null
    val levelCount = ktx.readIntLe(LEVEL_COUNT_OFFSET)
    val expectedLevels = Int.SIZE_BITS - maxOf(width, height).countLeadingZeroBits()
    val format = if (isSrgb) ASTC_4X4_SRGB_FORMAT else ASTC_4X4_UNORM_FORMAT
    val isExpectedFormat = ktx.readIntLe(VK_FORMAT_OFFSET) == format
    val isExpectedWidth = ktx.readIntLe(PIXEL_WIDTH_OFFSET) == width
    val isExpectedHeight = ktx.readIntLe(PIXEL_HEIGHT_OFFSET) == height
    val isFlat = ktx.readIntLe(PIXEL_DEPTH_OFFSET) == 0
    val isSingleLayer = ktx.readIntLe(LAYER_COUNT_OFFSET) <= 1
    val isSingleFace = ktx.readIntLe(FACE_COUNT_OFFSET) == 1
    val isUncompressed = ktx.readIntLe(SUPERCOMPRESSION_OFFSET) == 0
    val isFullChain = levelCount == expectedLevels
    val hasLevelIndex = ktx.size >= LEVEL_INDEX_OFFSET + levelCount * LEVEL_INDEX_ENTRY_SIZE
    val isExpected = listOf(
        isExpectedFormat,
        isExpectedWidth,
        isExpectedHeight,
        isFlat,
        isSingleLayer,
        isSingleFace,
        isUncompressed,
        isFullChain,
        hasLevelIndex,
    ).all { isMet -> isMet }
    if (!isExpected) return null
    return List(levelCount) { level ->
        val entry = LEVEL_INDEX_OFFSET + level * LEVEL_INDEX_ENTRY_SIZE
        val offset = ktx.readLongLe(entry).toInt()
        val length = ktx.readLongLe(entry + LEVEL_LENGTH_OFFSET).toInt()
        val blocks = computeAstcBlocks(width, level) * computeAstcBlocks(height, level)
        if (length != blocks * ASTC_BLOCK_BYTES) return null
        ktx.region(offset, length) ?: return null
    }
}

internal fun readBakedRgba(ktx: ByteArray, width: Int, height: Int): ByteArray? {
    val lengthOffset = LEVEL_INDEX_OFFSET + LEVEL_LENGTH_OFFSET
    val size = width * height * RGBA_BYTES
    if (ktx.size <= lengthOffset + Long.SIZE_BYTES || !isKtx2(ktx)) return null
    val isUncompressed = ktx.readIntLe(SUPERCOMPRESSION_OFFSET) == 0
    val isExpectedWidth = ktx.readIntLe(PIXEL_WIDTH_OFFSET) == width
    val isExpectedHeight = ktx.readIntLe(PIXEL_HEIGHT_OFFSET) == height
    val isExpectedSize = ktx.readLongLe(lengthOffset) == size.toLong()
    val isExpected = listOf(
        isUncompressed,
        isExpectedWidth,
        isExpectedHeight,
        isExpectedSize,
    ).all { isMet -> isMet }
    if (!isExpected) return null
    return ktx.region(ktx.readLongLe(LEVEL_INDEX_OFFSET).toInt(), size)
}

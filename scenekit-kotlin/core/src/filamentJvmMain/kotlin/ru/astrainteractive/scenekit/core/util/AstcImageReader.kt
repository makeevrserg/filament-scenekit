package ru.astrainteractive.scenekit.core.util

import ru.astrainteractive.scenekit.core.material.model.AstcBlockSize
import ru.astrainteractive.scenekit.core.material.model.AstcImage
import ru.astrainteractive.scenekit.core.material.model.Ktx2Header
import java.nio.ByteBuffer
import java.nio.ByteOrder

internal fun computeMipLevelSize(size: Int, level: Int): Int = maxOf(1, size shr level)

private fun resolveAstcBlockSize(vkFormat: Int, isSrgb: Boolean): AstcBlockSize? = when {
    isSrgb && vkFormat == Ktx2Header.VK_FORMAT_ASTC_4X4_SRGB -> AstcBlockSize.B4X4
    !isSrgb && vkFormat == Ktx2Header.VK_FORMAT_ASTC_4X4_UNORM -> AstcBlockSize.B4X4
    isSrgb && vkFormat == Ktx2Header.VK_FORMAT_ASTC_6X6_SRGB -> AstcBlockSize.B6X6
    !isSrgb && vkFormat == Ktx2Header.VK_FORMAT_ASTC_6X6_UNORM -> AstcBlockSize.B6X6
    isSrgb && vkFormat == Ktx2Header.VK_FORMAT_ASTC_8X8_SRGB -> AstcBlockSize.B8X8
    !isSrgb && vkFormat == Ktx2Header.VK_FORMAT_ASTC_8X8_UNORM -> AstcBlockSize.B8X8
    else -> null
}

private fun computeAstcLevelBytes(
    width: Int,
    height: Int,
    level: Int,
    blockEdge: Int,
): Long {
    val columns = (computeMipLevelSize(width, level) + blockEdge - 1) / blockEdge
    val rows = (computeMipLevelSize(height, level) + blockEdge - 1) / blockEdge
    return columns.toLong() * rows * Ktx2Header.BLOCK_BYTES
}

internal fun readAstcImage(
    file: ByteBuffer,
    width: Int,
    height: Int,
    isSrgb: Boolean,
): AstcImage? {
    if (width <= 0 || height <= 0) return null
    val ktx = file.duplicate().order(ByteOrder.LITTLE_ENDIAN)
    val hasHeader = ktx.limit() >= Ktx2Header.LEVEL_INDEX_AT
    if (!hasHeader) return null
    val hasIdentifier = Ktx2Header.IDENTIFIER.indices.all { at -> ktx.get(at) == Ktx2Header.IDENTIFIER[at] }
    if (!hasIdentifier) return null

    val blockSize = resolveAstcBlockSize(ktx.getInt(Ktx2Header.VK_FORMAT_AT), isSrgb) ?: return null
    val levelCount = ktx.getInt(Ktx2Header.LEVEL_COUNT_AT)
    val expectedLevels = Int.SIZE_BITS - Integer.numberOfLeadingZeros(maxOf(width, height))
    val hasValidSize = ktx.getInt(Ktx2Header.WIDTH_AT) == width && ktx.getInt(Ktx2Header.HEIGHT_AT) == height
    val hasValidLayout = ktx.getInt(Ktx2Header.DEPTH_AT) == 0 && ktx.getInt(Ktx2Header.LAYER_COUNT_AT) <= 1
    val hasValidFaces = ktx.getInt(Ktx2Header.FACE_COUNT_AT) == 1 && ktx.getInt(Ktx2Header.SUPERCOMPRESSION_AT) == 0
    val hasValidLevels = levelCount == expectedLevels
    val hasIndexBytes = ktx.limit() >= Ktx2Header.LEVEL_INDEX_AT + levelCount * Ktx2Header.LEVEL_INDEX_BYTES
    val isExpected = hasValidSize && hasValidLayout && hasValidFaces && hasValidLevels && hasIndexBytes
    if (!isExpected) return null

    val limit = ktx.limit().toLong()
    val levels = (0 until levelCount).map { level ->
        val entry = Ktx2Header.LEVEL_INDEX_AT + level * Ktx2Header.LEVEL_INDEX_BYTES
        val offset = ktx.getLong(entry)
        val length = ktx.getLong(entry + Long.SIZE_BYTES)
        val expectedLength = computeAstcLevelBytes(
            width = width,
            height = height,
            level = level,
            blockEdge = blockSize.edge,
        )
        val isInvalid = offset < 0 || length != expectedLength || offset > limit - length
        if (isInvalid) return null
        ktx.sliceRegion(offset.toInt(), length.toInt())
    }
    return AstcImage(blockSize = blockSize, levels = levels)
}

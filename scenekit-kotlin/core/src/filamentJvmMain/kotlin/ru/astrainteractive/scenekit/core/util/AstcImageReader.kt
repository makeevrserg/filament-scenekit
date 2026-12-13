package ru.astrainteractive.scenekit.core.util

import ru.astrainteractive.scenekit.core.material.model.AstcImage
import ru.astrainteractive.scenekit.core.material.model.Ktx2Header
import java.nio.ByteBuffer
import java.nio.ByteOrder

internal fun computeMipLevelSize(size: Int, level: Int): Int = maxOf(1, size shr level)

private fun computeAstcLevelBytes(
    width: Int,
    height: Int,
    level: Int,
): Long {
    val columns = (computeMipLevelSize(width, level) + Ktx2Header.BLOCK_EDGE - 1) / Ktx2Header.BLOCK_EDGE
    val rows = (computeMipLevelSize(height, level) + Ktx2Header.BLOCK_EDGE - 1) / Ktx2Header.BLOCK_EDGE
    return columns.toLong() * rows * Ktx2Header.BLOCK_BYTES
}

internal fun readAstcImage(
    file: ByteBuffer,
    width: Int,
    height: Int,
    isSrgb: Boolean,
): AstcImage? {
    val ktx = file.duplicate().order(ByteOrder.LITTLE_ENDIAN)
    val hasHeader = ktx.limit() >= Ktx2Header.LEVEL_INDEX_AT
    if (!hasHeader) return null
    val hasIdentifier = Ktx2Header.IDENTIFIER.indices.all { at -> ktx.get(at) == Ktx2Header.IDENTIFIER[at] }
    if (!hasIdentifier) return null

    val levelCount = ktx.getInt(Ktx2Header.LEVEL_COUNT_AT)
    val expectedFormat = if (isSrgb) Ktx2Header.VK_FORMAT_ASTC_4X4_SRGB else Ktx2Header.VK_FORMAT_ASTC_4X4_UNORM
    val expectedLevels = Int.SIZE_BITS - Integer.numberOfLeadingZeros(maxOf(width, height))
    val hasValidFormat = ktx.getInt(Ktx2Header.VK_FORMAT_AT) == expectedFormat
    val hasValidSize = ktx.getInt(Ktx2Header.WIDTH_AT) == width && ktx.getInt(Ktx2Header.HEIGHT_AT) == height
    val hasValidLayout = ktx.getInt(Ktx2Header.DEPTH_AT) == 0 && ktx.getInt(Ktx2Header.LAYER_COUNT_AT) <= 1
    val hasValidFaces = ktx.getInt(Ktx2Header.FACE_COUNT_AT) == 1 && ktx.getInt(Ktx2Header.SUPERCOMPRESSION_AT) == 0
    val hasValidLevels = levelCount == expectedLevels
    val hasIndexBytes = ktx.limit() >= Ktx2Header.LEVEL_INDEX_AT + levelCount * Ktx2Header.LEVEL_INDEX_BYTES
    val isLayoutValid = hasValidFormat && hasValidSize && hasValidLayout
    val isExpected = isLayoutValid && hasValidFaces && hasValidLevels && hasIndexBytes
    if (!isExpected) return null

    val levels = (0 until levelCount).map { level ->
        val entry = Ktx2Header.LEVEL_INDEX_AT + level * Ktx2Header.LEVEL_INDEX_BYTES
        val offset = ktx.getLong(entry)
        val length = ktx.getLong(entry + Long.SIZE_BYTES)
        val expectedLength = computeAstcLevelBytes(
            width = width,
            height = height,
            level = level,
        )
        val isInvalid = offset < 0 || length != expectedLength || offset + length > ktx.limit()
        if (isInvalid) return null
        ktx.sliceRegion(offset.toInt(), length.toInt())
    }
    return AstcImage(levels)
}

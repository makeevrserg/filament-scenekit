package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.util.region
import java.nio.ByteBuffer
import java.nio.ByteOrder

internal class AstcImage(val levels: List<ByteBuffer>)

internal fun readAstcImage(file: ByteBuffer, width: Int, height: Int, isSrgb: Boolean): AstcImage? {
    val ktx = file.duplicate().order(ByteOrder.LITTLE_ENDIAN)
    if (ktx.limit() < LEVEL_INDEX_AT || !KTX2_IDENTIFIER.indices.all { at -> ktx.get(at) == KTX2_IDENTIFIER[at] }) return null
    val levelCount = ktx.getInt(LEVEL_COUNT_AT)
    val expectedFormat = if (isSrgb) VK_FORMAT_ASTC_4X4_SRGB else VK_FORMAT_ASTC_4X4_UNORM
    val isExpected = ktx.getInt(VK_FORMAT_AT) == expectedFormat &&
        ktx.getInt(WIDTH_AT) == width &&
        ktx.getInt(HEIGHT_AT) == height &&
        ktx.getInt(DEPTH_AT) == 0 &&
        ktx.getInt(LAYER_COUNT_AT) <= 1 &&
        ktx.getInt(FACE_COUNT_AT) == 1 &&
        ktx.getInt(SUPERCOMPRESSION_AT) == 0 &&
        levelCount == Int.SIZE_BITS - Integer.numberOfLeadingZeros(maxOf(width, height)) &&
        ktx.limit() >= LEVEL_INDEX_AT + levelCount * LEVEL_INDEX_BYTES
    if (!isExpected) return null
    val levels = (0 until levelCount).map { level ->
        val entry = LEVEL_INDEX_AT + level * LEVEL_INDEX_BYTES
        val offset = ktx.getLong(entry)
        val length = ktx.getLong(entry + Long.SIZE_BYTES)
        if (offset < 0 || length != levelBytes(width, height, level) || offset + length > ktx.limit()) return null
        ktx.region(offset.toInt(), length.toInt())
    }
    return AstcImage(levels)
}

internal fun levelSize(size: Int, level: Int): Int = maxOf(1, size shr level)

private fun levelBytes(width: Int, height: Int, level: Int): Long {
    val columns = (levelSize(width, level) + BLOCK_EDGE - 1) / BLOCK_EDGE
    val rows = (levelSize(height, level) + BLOCK_EDGE - 1) / BLOCK_EDGE
    return columns.toLong() * rows * BLOCK_BYTES
}

private const val VK_FORMAT_ASTC_4X4_UNORM = 157
private const val VK_FORMAT_ASTC_4X4_SRGB = 158
private const val VK_FORMAT_AT = 12
private const val WIDTH_AT = 20
private const val HEIGHT_AT = 24
private const val DEPTH_AT = 28
private const val LAYER_COUNT_AT = 32
private const val FACE_COUNT_AT = 36
private const val LEVEL_COUNT_AT = 40
private const val SUPERCOMPRESSION_AT = 44
private const val LEVEL_INDEX_AT = 80
private const val LEVEL_INDEX_BYTES = 24
private const val BLOCK_EDGE = 4
private const val BLOCK_BYTES = 16L
private val KTX2_IDENTIFIER = byteArrayOf(0xAB.toByte(), 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB.toByte(), 0x0D, 0x0A, 0x1A, 0x0A)

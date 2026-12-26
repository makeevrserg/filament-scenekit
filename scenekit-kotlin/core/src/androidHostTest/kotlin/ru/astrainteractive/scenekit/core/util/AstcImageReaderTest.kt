package ru.astrainteractive.scenekit.core.util

import ru.astrainteractive.scenekit.core.material.model.AstcBlockSize
import ru.astrainteractive.scenekit.core.material.model.Ktx2Header
import java.nio.ByteBuffer
import java.nio.ByteOrder
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertNull

class AstcImageReaderTest {
    private data class AstcFormatCase(
        val vkFormat: Int,
        val isSrgb: Boolean,
        val blockSize: AstcBlockSize,
    )

    private fun buildSyntheticKtx2(
        width: Int,
        height: Int,
        vkFormat: Int,
        blockEdge: Int,
    ): ByteBuffer {
        val levelCount = Int.SIZE_BITS - Integer.numberOfLeadingZeros(maxOf(width, height))
        val levelLengths = LongArray(levelCount) { level ->
            val levelW = computeMipLevelSize(width, level)
            val levelH = computeMipLevelSize(height, level)
            val blocksX = (levelW + blockEdge - 1) / blockEdge
            val blocksY = (levelH + blockEdge - 1) / blockEdge
            blocksX.toLong() * blocksY * Ktx2Header.BLOCK_BYTES
        }
        val dataStart = Ktx2Header.LEVEL_INDEX_AT + levelCount * Ktx2Header.LEVEL_INDEX_BYTES
        val totalBytes = dataStart + levelLengths.sum().toInt()
        val buffer = ByteBuffer.allocate(totalBytes).order(ByteOrder.LITTLE_ENDIAN)
        Ktx2Header.IDENTIFIER.forEachIndexed { index, byte -> buffer.put(index, byte) }
        buffer.putInt(Ktx2Header.VK_FORMAT_AT, vkFormat)
        buffer.putInt(Ktx2Header.WIDTH_AT, width)
        buffer.putInt(Ktx2Header.HEIGHT_AT, height)
        buffer.putInt(Ktx2Header.DEPTH_AT, 0)
        buffer.putInt(Ktx2Header.LAYER_COUNT_AT, 0)
        buffer.putInt(Ktx2Header.FACE_COUNT_AT, 1)
        buffer.putInt(Ktx2Header.LEVEL_COUNT_AT, levelCount)
        buffer.putInt(Ktx2Header.SUPERCOMPRESSION_AT, 0)

        var offset = dataStart.toLong()
        levelLengths.forEachIndexed { level, length ->
            val entry = Ktx2Header.LEVEL_INDEX_AT + level * Ktx2Header.LEVEL_INDEX_BYTES
            buffer.putLong(entry, offset)
            buffer.putLong(entry + Long.SIZE_BYTES, length)
            buffer.putLong(entry + 2 * Long.SIZE_BYTES, length)
            offset += length
        }
        return buffer
    }

    @Test
    fun GIVEN_valid_4x4_6x6_8x8_ktx2_WHEN_read_THEN_parses_matching_block_size_and_mip_chain() {
        val cases = listOf(
            AstcFormatCase(Ktx2Header.VK_FORMAT_ASTC_4X4_UNORM, false, AstcBlockSize.B4X4),
            AstcFormatCase(Ktx2Header.VK_FORMAT_ASTC_4X4_SRGB, true, AstcBlockSize.B4X4),
            AstcFormatCase(Ktx2Header.VK_FORMAT_ASTC_6X6_UNORM, false, AstcBlockSize.B6X6),
            AstcFormatCase(Ktx2Header.VK_FORMAT_ASTC_6X6_SRGB, true, AstcBlockSize.B6X6),
            AstcFormatCase(Ktx2Header.VK_FORMAT_ASTC_8X8_UNORM, false, AstcBlockSize.B8X8),
            AstcFormatCase(Ktx2Header.VK_FORMAT_ASTC_8X8_SRGB, true, AstcBlockSize.B8X8),
        )
        cases.forEach { formatCase ->
            val buffer = buildSyntheticKtx2(
                width = 50,
                height = 30,
                vkFormat = formatCase.vkFormat,
                blockEdge = formatCase.blockSize.edge,
            )

            val parsed = readAstcImage(
                file = buffer,
                width = 50,
                height = 30,
                isSrgb = formatCase.isSrgb,
            )

            assertNotNull(parsed)
            assertEquals(formatCase.blockSize, parsed.blockSize)
            assertEquals(6, parsed.levels.size)
            val edge = formatCase.blockSize.edge
            val expectedLevel0Blocks = ((50 + edge - 1) / edge) * ((30 + edge - 1) / edge)
            assertEquals(expectedLevel0Blocks * Ktx2Header.BLOCK_BYTES.toInt(), parsed.levels[0].remaining())
        }
    }

    @Test
    fun GIVEN_mismatched_srgb_or_unknown_vk_format_WHEN_read_THEN_returns_null() {
        val srgb6x6 = buildSyntheticKtx2(64, 64, Ktx2Header.VK_FORMAT_ASTC_6X6_SRGB, 6)
        assertNull(readAstcImage(srgb6x6, width = 64, height = 64, isSrgb = false))

        val unorm8x8 = buildSyntheticKtx2(64, 64, Ktx2Header.VK_FORMAT_ASTC_8X8_UNORM, 8)
        assertNull(readAstcImage(unorm8x8, width = 64, height = 64, isSrgb = true))

        val unknownFormat = buildSyntheticKtx2(64, 64, vkFormat = 999, blockEdge = 4)
        assertNull(readAstcImage(unknownFormat, width = 64, height = 64, isSrgb = false))
    }

    @Test
    fun GIVEN_wrong_level_length_or_truncated_ktx2_WHEN_read_THEN_returns_null() {
        val wrongLevelSize = buildSyntheticKtx2(64, 64, Ktx2Header.VK_FORMAT_ASTC_6X6_SRGB, blockEdge = 4)
        assertNull(readAstcImage(wrongLevelSize, width = 64, height = 64, isSrgb = true))

        val valid = buildSyntheticKtx2(64, 64, Ktx2Header.VK_FORMAT_ASTC_8X8_SRGB, blockEdge = 8)
        val truncated = valid.duplicate()
        truncated.limit(valid.limit() - 8)
        assertNull(readAstcImage(truncated, width = 64, height = 64, isSrgb = true))

        val badMagic = ByteBuffer.allocate(256)
        assertNull(readAstcImage(badMagic, width = 64, height = 64, isSrgb = true))
    }
}

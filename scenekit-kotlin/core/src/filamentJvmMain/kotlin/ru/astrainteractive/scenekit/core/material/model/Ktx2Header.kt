package ru.astrainteractive.scenekit.core.material.model

internal object Ktx2Header {
    const val VK_FORMAT_ASTC_4X4_UNORM: Int = 157
    const val VK_FORMAT_ASTC_4X4_SRGB: Int = 158
    const val VK_FORMAT_ASTC_6X6_UNORM: Int = 165
    const val VK_FORMAT_ASTC_6X6_SRGB: Int = 166
    const val VK_FORMAT_ASTC_8X8_UNORM: Int = 171
    const val VK_FORMAT_ASTC_8X8_SRGB: Int = 172
    const val VK_FORMAT_AT: Int = 12
    const val WIDTH_AT: Int = 20
    const val HEIGHT_AT: Int = 24
    const val DEPTH_AT: Int = 28
    const val LAYER_COUNT_AT: Int = 32
    const val FACE_COUNT_AT: Int = 36
    const val LEVEL_COUNT_AT: Int = 40
    const val SUPERCOMPRESSION_AT: Int = 44
    const val LEVEL_INDEX_AT: Int = 80
    const val LEVEL_LENGTH_AT: Int = 88
    const val LEVEL_INDEX_BYTES: Int = 24
    const val BLOCK_BYTES: Long = 16L
    val IDENTIFIER: ByteArray = byteArrayOf(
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
}

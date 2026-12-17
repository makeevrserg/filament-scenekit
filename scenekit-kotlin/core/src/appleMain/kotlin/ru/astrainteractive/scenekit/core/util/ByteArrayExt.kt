package ru.astrainteractive.scenekit.core.util

import kotlinx.cinterop.addressOf
import kotlinx.cinterop.usePinned
import platform.posix.memcpy

private const val BYTE_MASK = 0xFF
private const val INT_MASK = 0xFFFF_FFFFL

internal fun ByteArray.toFloatArray(): FloatArray {
    val out = FloatArray(size / Float.SIZE_BYTES)
    if (out.isEmpty()) return out
    val byteCount = out.size * Float.SIZE_BYTES
    out.usePinned { target ->
        usePinned { source ->
            memcpy(
                target.addressOf(0),
                source.addressOf(0),
                byteCount.toULong(),
            )
        }
    }
    return out
}

internal fun ByteArray.toIntArray(): IntArray {
    val out = IntArray(size / Int.SIZE_BYTES)
    if (out.isEmpty()) return out
    val byteCount = out.size * Int.SIZE_BYTES
    out.usePinned { target ->
        usePinned { source ->
            memcpy(
                target.addressOf(0),
                source.addressOf(0),
                byteCount.toULong(),
            )
        }
    }
    return out
}

internal fun ByteArray.readIntLe(offset: Int): Int {
    val byte0 = this[offset].toInt() and BYTE_MASK
    val byte1 = this[offset + 1].toInt() and BYTE_MASK
    val byte2 = this[offset + 2].toInt() and BYTE_MASK
    val byte3 = this[offset + 3].toInt() and BYTE_MASK
    return byte0 or (byte1 shl 8) or (byte2 shl 16) or (byte3 shl 24)
}

internal fun ByteArray.readLongLe(offset: Int): Long {
    val low = readIntLe(offset).toLong() and INT_MASK
    val high = readIntLe(offset + Int.SIZE_BYTES).toLong() and INT_MASK
    return low or (high shl Int.SIZE_BITS)
}

internal fun ByteArray.readFloatLe(offset: Int): Float = Float.fromBits(readIntLe(offset))

internal fun ByteArray.region(offset: Int, length: Int): ByteArray? {
    if (offset < 0 || length < 0 || offset + length > size) return null
    return copyOfRange(offset, offset + length)
}

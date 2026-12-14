package ru.astrainteractive.scenekit.core.util

import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.IntBuffer

internal fun IntArray.toLittleEndianByteArray(): ByteArray {
    val out = ByteBuffer.allocate(size * Int.SIZE_BYTES).order(ByteOrder.LITTLE_ENDIAN)
    out.asIntBuffer().put(this)
    return out.array()
}

internal fun IntArray.toDirectIntBuffer(): IntBuffer {
    val buffer = ByteBuffer.allocateDirect(size * Int.SIZE_BYTES)
        .order(ByteOrder.nativeOrder())
        .asIntBuffer()
    buffer.put(this)
    buffer.flip()
    return buffer
}

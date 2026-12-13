package ru.astrainteractive.scenekit.core.util

import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.FloatBuffer

internal fun FloatArray.toLittleEndianByteArray(): ByteArray {
    val out = ByteBuffer.allocate(size * Float.SIZE_BYTES).order(ByteOrder.LITTLE_ENDIAN)
    out.asFloatBuffer().put(this)
    return out.array()
}

internal fun FloatArray.toDirectFloatBuffer(): FloatBuffer {
    val buffer = ByteBuffer.allocateDirect(size * Float.SIZE_BYTES)
        .order(ByteOrder.nativeOrder())
        .asFloatBuffer()
    buffer.put(this)
    buffer.flip()
    return buffer
}

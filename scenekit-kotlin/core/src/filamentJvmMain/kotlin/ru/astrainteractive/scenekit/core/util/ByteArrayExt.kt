package ru.astrainteractive.scenekit.core.util

import java.nio.ByteBuffer
import java.nio.ByteOrder

internal fun ByteArray.toDirectByteBuffer(): ByteBuffer {
    val buffer = ByteBuffer.allocateDirect(size).order(ByteOrder.nativeOrder())
    buffer.put(this)
    buffer.flip()
    return buffer
}

internal fun ByteArray.toLittleEndianFloatArray(): FloatArray {
    val out = FloatArray(size / Float.SIZE_BYTES)
    ByteBuffer.wrap(this)
        .order(ByteOrder.LITTLE_ENDIAN)
        .asFloatBuffer()
        .get(out)
    return out
}

internal fun ByteArray.toLittleEndianIntArray(): IntArray {
    val out = IntArray(size / Int.SIZE_BYTES)
    ByteBuffer.wrap(this)
        .order(ByteOrder.LITTLE_ENDIAN)
        .asIntBuffer()
        .get(out)
    return out
}

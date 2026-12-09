package com.flipperdevices.scenekit.core.util

import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.FloatBuffer

internal fun direct(bytes: ByteArray): ByteBuffer = ByteBuffer.allocateDirect(bytes.size).order(ByteOrder.nativeOrder()).put(bytes).also { it.flip() }

internal fun ByteBuffer.region(offset: Int, length: Int): ByteBuffer {
    val view = duplicate()
    view.limit(offset + length)
    view.position(offset)
    return view.slice()
}

internal fun FloatBuffer.region(offset: Int, length: Int): FloatBuffer {
    val view = duplicate()
    view.limit(offset + length)
    view.position(offset)
    return view.slice()
}

internal fun ByteArray.littleEndianFloats(): FloatArray {
    val out = FloatArray(size / Float.SIZE_BYTES)
    ByteBuffer.wrap(this).order(ByteOrder.LITTLE_ENDIAN).asFloatBuffer().get(out)
    return out
}

internal fun FloatArray.littleEndianBytes(): ByteArray {
    val out = ByteBuffer.allocate(size * Float.SIZE_BYTES).order(ByteOrder.LITTLE_ENDIAN)
    out.asFloatBuffer().put(this)
    return out.array()
}

internal fun ByteArray.littleEndianInts(): IntArray {
    val out = IntArray(size / Int.SIZE_BYTES)
    ByteBuffer.wrap(this).order(ByteOrder.LITTLE_ENDIAN).asIntBuffer().get(out)
    return out
}

package ru.astrainteractive.scenekit.core.util

import uniffi.sk_ffi.ByteRange
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.FloatBuffer

internal fun ByteBuffer.sliceRegion(offset: Int, length: Int): ByteBuffer {
    val view = duplicate()
    view.limit(offset + length)
    view.position(offset)
    return view.slice()
}

internal fun ByteBuffer.sliceLittleEndianRegion(range: ByteRange): ByteBuffer {
    return sliceRegion(range.offset.toInt(), range.length.toInt()).order(ByteOrder.LITTLE_ENDIAN)
}

internal fun ByteBuffer.sliceFloatRegion(offset: Int, length: Int): FloatBuffer {
    return sliceRegion(offset, length)
        .order(ByteOrder.LITTLE_ENDIAN)
        .asFloatBuffer()
}

internal fun ByteBuffer.copyToDirectBuffer(): ByteBuffer {
    val out = ByteBuffer.allocateDirect(remaining()).order(ByteOrder.nativeOrder())
    out.put(this)
    out.flip()
    return out
}

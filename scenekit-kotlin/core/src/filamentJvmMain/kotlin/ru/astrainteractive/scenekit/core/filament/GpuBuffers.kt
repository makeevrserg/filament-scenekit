package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Box
import java.nio.Buffer
import java.nio.ByteBuffer
import java.nio.IntBuffer

internal class GpuBuffers(
    val count: Int,
    val positions: Buffer,
    val quats: ByteBuffer,
    val colors: ByteBuffer,
    val uvs: Buffer,
    val indices: IntBuffer,
    val box: Box,
)

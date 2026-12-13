package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine
import com.google.android.filament.Texture
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.ConcurrentLinkedQueue
import java.util.concurrent.Executor

internal class InstanceTextureUploader(private val engine: Engine) : AutoCloseable {
    private val textures = mutableListOf<Texture>()
    private val uploadBuffers = ConcurrentHashMap<Int, ConcurrentLinkedQueue<ByteBuffer>>()
    private val runInline = Executor(Runnable::run)

    fun buildInstanceTexture(rows: Int, columns: Int = INSTANCE_COLUMNS): Texture {
        val texture = Texture.Builder()
            .width(columns)
            .height(rows)
            .levels(1)
            .sampler(Texture.Sampler.SAMPLER_2D)
            .format(Texture.InternalFormat.RGBA32F)
            .usage(Texture.Usage.DEFAULT)
            .build(engine)
        textures += texture
        return texture
    }

    fun uploadInstances(
        texture: Texture,
        rows: ByteBuffer,
        bytes: Int = rows.remaining(),
    ) {
        val free = uploadBuffers.computeIfAbsent(bytes) { ConcurrentLinkedQueue() }
        val buffer = free.poll() ?: ByteBuffer.allocateDirect(bytes).order(ByteOrder.nativeOrder())
        buffer.clear()
        buffer.put(rows.duplicate())
        while (buffer.hasRemaining()) buffer.put(0)
        buffer.flip()
        val descriptor = Texture.PixelBufferDescriptor(
            buffer,
            Texture.Format.RGBA,
            Texture.Type.FLOAT,
            1,
            0,
            0,
            0,
            runInline,
        ) { free.offer(buffer) }
        texture.setImage(
            engine,
            0,
            descriptor,
        )
    }

    fun uploadInstancePositions(
        texture: Texture,
        rows: ByteBuffer,
        count: Int,
    ): Int {
        val bytes = count * POSITION_BYTES
        val free = uploadBuffers.computeIfAbsent(bytes) { ConcurrentLinkedQueue() }
        val buffer = free.poll() ?: ByteBuffer.allocateDirect(bytes).order(ByteOrder.nativeOrder())
        buffer.clear()
        val source = rows.duplicate().order(ByteOrder.nativeOrder()).asLongBuffer()
        val target = buffer.asLongBuffer()
        for (row in 0 until count) {
            target.put(row * POSITION_LONGS, source.get(row * INSTANCE_ROW_LONGS + POSITION_LONG_OFFSET))
            target.put(row * POSITION_LONGS + 1, source.get(row * INSTANCE_ROW_LONGS + POSITION_LONG_OFFSET + 1))
        }
        buffer.limit(bytes)
        val descriptor = Texture.PixelBufferDescriptor(
            buffer,
            Texture.Format.RGBA,
            Texture.Type.FLOAT,
            1,
            0,
            0,
            0,
            runInline,
        ) { free.offer(buffer) }
        texture.setImage(
            engine,
            0,
            INSTANCE_POSITION_COLUMN,
            0,
            1,
            count,
            descriptor,
        )
        return bytes
    }

    fun releaseTexture(texture: Texture) {
        textures.remove(texture)
        engine.destroyTexture(texture)
    }

    override fun close() {
        textures.forEach(engine::destroyTexture)
        textures.clear()
    }

    companion object {
        const val INSTANCE_COLUMNS: Int = 4
        private const val INSTANCE_POSITION_COLUMN = 3
        private const val POSITION_BYTES = 16
        private const val POSITION_LONGS = 2
        private const val INSTANCE_ROW_LONGS = 8
        private const val POSITION_LONG_OFFSET = 6
    }
}

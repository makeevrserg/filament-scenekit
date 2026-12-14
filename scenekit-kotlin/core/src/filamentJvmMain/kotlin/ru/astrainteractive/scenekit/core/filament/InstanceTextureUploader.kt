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

    private fun computeBucketCapacity(bytes: Int): Int {
        val target = bytes.coerceAtLeast(MIN_POOL_BYTES)
        val highest = Integer.highestOneBit(target)
        return if (highest == target) target else highest shl 1
    }

    private fun acquireBuffer(bytes: Int): ByteBuffer {
        val capacity = computeBucketCapacity(bytes)
        val free = uploadBuffers.computeIfAbsent(capacity) { ConcurrentLinkedQueue() }
        val buffer = free.poll() ?: ByteBuffer.allocateDirect(capacity).order(ByteOrder.nativeOrder())
        buffer.clear()
        return buffer
    }

    private fun releaseBuffer(buffer: ByteBuffer) {
        val free = uploadBuffers[buffer.capacity()] ?: return
        if (free.size < MAX_POOL_PER_BUCKET) free.offer(buffer)
    }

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
        val buffer = acquireBuffer(bytes)
        buffer.put(rows.duplicate())
        while (buffer.position() < bytes) buffer.put(0)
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
        ) { releaseBuffer(buffer) }
        texture.setImage(
            engine,
            0,
            descriptor,
        )
    }

    fun uploadInstanceRows(
        texture: Texture,
        rows: ByteBuffer,
        rowCount: Int,
        columns: Int = INSTANCE_COLUMNS,
    ) {
        val bytes = rowCount * columns * TEXEL_BYTES
        val buffer = acquireBuffer(bytes)
        buffer.put(rows.duplicate())
        while (buffer.position() < bytes) buffer.put(0)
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
        ) { releaseBuffer(buffer) }
        texture.setImage(
            engine,
            0,
            0,
            0,
            columns,
            rowCount,
            descriptor,
        )
    }

    fun uploadInstancePositions(
        texture: Texture,
        rows: ByteBuffer,
        count: Int,
    ): Int {
        val bytes = count * POSITION_BYTES
        val buffer = acquireBuffer(bytes)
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
        ) { releaseBuffer(buffer) }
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
        uploadBuffers.clear()
    }

    companion object {
        const val INSTANCE_COLUMNS: Int = 4
        private const val INSTANCE_POSITION_COLUMN = 3
        private const val TEXEL_BYTES = 16
        private const val POSITION_BYTES = 16
        private const val POSITION_LONGS = 2
        private const val INSTANCE_ROW_LONGS = 8
        private const val POSITION_LONG_OFFSET = 6
        private const val MIN_POOL_BYTES = 256
        private const val MAX_POOL_PER_BUCKET = 4
    }
}

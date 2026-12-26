package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.BlobCache
import okio.Buffer
import okio.ByteString
import okio.ByteString.Companion.encodeUtf8
import okio.ByteString.Companion.toByteString
import okio.FileSystem
import okio.IOException
import okio.Path
import okio.Path.Companion.toPath
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import java.nio.ByteBuffer
import java.util.UUID

internal class PipelineCacheFile(
    private val fileSystem: FileSystem,
    private val path: Path,
    private val logger: SceneLogger,
) : BlobCache {
    private var pending: CachedBlob? = null
    private var loadedBytes = 0
    private var isRefused = false

    private fun refuse(reason: String): CachedBlob? {
        isRefused = true
        logger.warn(LOG_TAG, "pipeline cache refused: $path ($reason)")
        return null
    }

    private fun parseBlob(content: ByteString): CachedBlob? {
        if (!content.startsWith(MAGIC)) return refuse("not a pipeline cache of this version")
        if (content.size < HEADER_SIZE) return refuse("no header")
        val keySize = content.substring(HASH_END, HEADER_SIZE).asByteBuffer().getInt()
        if (keySize !in 0..content.size - HEADER_SIZE) return refuse("wrong size")
        val hash = content.substring(MAGIC.size, HASH_END)
        if (content.substring(HASH_END).sha256() != hash) return refuse("corrupt")
        return CachedBlob(
            key = content.substring(HEADER_SIZE, HEADER_SIZE + keySize),
            value = content.substring(HEADER_SIZE + keySize),
        )
    }

    private fun loadBlob(): CachedBlob? {
        return try {
            if (fileSystem.exists(path)) parseBlob(fileSystem.read(path) { readByteString() }) else null
        } catch (t: IOException) {
            logger.warn(LOG_TAG, "pipeline cache not read: $path", t)
            null
        }
    }

    private fun saveBlob(blob: CachedBlob) {
        val body = Buffer()
            .writeInt(blob.key.size)
            .write(blob.key)
            .write(blob.value)
            .readByteString()
        val temporary = "$path.${UUID.randomUUID()}.tmp".toPath()
        path.parent?.let(fileSystem::createDirectories)
        try {
            fileSystem.write(temporary) {
                write(MAGIC)
                write(body.sha256())
                write(body)
            }
            fileSystem.atomicMove(temporary, path)
        } finally {
            fileSystem.delete(temporary)
        }
    }

    @Synchronized
    override fun insert(key: ByteBuffer, value: ByteBuffer) {
        pending = null
        val size = value.remaining()
        try {
            if (size > MAX_VALUE_SIZE) {
                fileSystem.delete(path)
                logger.warn(LOG_TAG, "pipeline cache dropped: $path ($size bytes)")
                return
            }
            saveBlob(CachedBlob(key.toByteString(), value.toByteString()))
            logger.info(LOG_TAG, "pipelineCacheWrittenBytes=$size")
        } catch (t: IOException) {
            logger.warn(LOG_TAG, "pipeline cache not written: $path", t)
        }
    }

    @Synchronized
    override fun retrieve(key: ByteBuffer, value: ByteBuffer): Int {
        val blob = pending ?: loadBlob() ?: return 0
        if (blob.key != key.toByteString()) return 0
        val size = blob.value.size
        if (size > value.capacity()) {
            pending = blob
            return size
        }
        value.put(blob.value.asByteBuffer())
        pending = null
        loadedBytes = size
        return size
    }

    @Synchronized
    fun formatStats(): String = "pipelineCacheLoadedBytes=$loadedBytes pipelineCacheRefused=$isRefused"

    private class CachedBlob(
        val key: ByteString,
        val value: ByteString,
    )

    private companion object {
        const val LOG_TAG = "SceneKitEngine"
        const val MAX_VALUE_SIZE = 8 * 1024 * 1024
        const val HASH_SIZE = 32
        val MAGIC = "SKPC0001".encodeUtf8()
        val HASH_END = MAGIC.size + HASH_SIZE
        val HEADER_SIZE = HASH_END + Int.SIZE_BYTES
    }
}

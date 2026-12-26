package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.BlobCache
import okio.Buffer
import okio.ByteString
import okio.ByteString.Companion.encodeUtf8
import okio.ByteString.Companion.toByteString
import okio.FileSystem
import okio.IOException
import okio.Path
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import java.nio.ByteBuffer
import java.util.UUID

internal class SceneBlobCache(
    private val fileSystem: FileSystem,
    private val directory: Path,
    private val logger: SceneLogger,
    private val maxTotalBytes: Long = MAX_TOTAL_BYTES,
) : BlobCache {
    private val pending = LinkedHashMap<ByteString, ByteString>(MAX_PENDING_ENTRIES, PENDING_LOAD_FACTOR, true)
    private var trackedFileSizes: MutableMap<String, Long>? = null
    private var trackedTotalBytes = 0L
    private var hits = 0
    private var misses = 0
    private var loadedBytes = 0L
    private var writtenCount = 0
    private var writtenBytes = 0L
    private var refusedCount = 0

    private fun resolveBlobPath(keyBytes: ByteString): Path = directory / "${keyBytes.sha256().hex()}$BLOB_SUFFIX"

    private fun refuse(path: Path, reason: String): ByteString? {
        refusedCount += 1
        logger.warn(LOG_TAG, "blob cache refused: $path ($reason)")
        return null
    }

    private fun parseBlob(
        path: Path,
        content: ByteString,
        expectedKey: ByteString,
    ): ByteString? {
        if (!content.startsWith(MAGIC)) return refuse(path, "invalid magic")
        if (content.size < HEADER_SIZE) return refuse(path, "truncated header")
        val keySize = content.substring(HASH_END, HEADER_SIZE).asByteBuffer().getInt()
        if (keySize !in 0..content.size - HEADER_SIZE) return refuse(path, "invalid key size")
        val storedHash = content.substring(MAGIC.size, HASH_END)
        if (content.substring(HASH_END).sha256() != storedHash) return refuse(path, "checksum mismatch")
        val storedKey = content.substring(HEADER_SIZE, HEADER_SIZE + keySize)
        if (storedKey != expectedKey) return refuse(path, "key mismatch")
        return content.substring(HEADER_SIZE + keySize)
    }

    private fun loadBlob(keyBytes: ByteString): ByteString? {
        val path = resolveBlobPath(keyBytes)
        return try {
            if (!fileSystem.exists(path)) return null
            val content = fileSystem.read(path) { readByteString() }
            parseBlob(
                path = path,
                content = content,
                expectedKey = keyBytes,
            )
        } catch (t: IOException) {
            logger.warn(LOG_TAG, "blob cache not read: $path", t)
            null
        }
    }

    private fun ensureTrackedSizes(): MutableMap<String, Long> {
        trackedFileSizes?.let { existing -> return existing }
        val sizes = HashMap<String, Long>()
        fileSystem.listOrNull(directory)
            .orEmpty()
            .filter { entry -> entry.name.endsWith(BLOB_SUFFIX) }
            .forEach { entry ->
                val metadata = fileSystem.metadataOrNull(entry)
                val size = metadata?.size
                if (metadata != null && metadata.isRegularFile && size != null) {
                    sizes[entry.name] = size
                }
            }
        trackedFileSizes = sizes
        trackedTotalBytes = sizes.values.sum()
        return sizes
    }

    private fun evictIfNeeded(protectedPath: Path) {
        val entries = fileSystem.listOrNull(directory)
            .orEmpty()
            .filter { entry -> entry.name.endsWith(BLOB_SUFFIX) }
            .mapNotNull { entry ->
                val metadata = fileSystem.metadataOrNull(entry)
                val size = metadata?.size
                if (metadata == null || !metadata.isRegularFile || size == null) {
                    null
                } else {
                    StoredBlobEntry(
                        path = entry,
                        size = size,
                        modifiedAtMillis = metadata.lastModifiedAtMillis ?: 0L,
                    )
                }
            }
        val sizes = HashMap<String, Long>(entries.size)
        entries.forEach { entry -> sizes[entry.path.name] = entry.size }
        trackedFileSizes = sizes
        trackedTotalBytes = sizes.values.sum()
        if (trackedTotalBytes <= maxTotalBytes) return
        val candidates = entries
            .filter { entry -> entry.path != protectedPath }
            .sortedWith(compareBy(StoredBlobEntry::modifiedAtMillis).thenBy { entry -> entry.path.name })
        for (candidate in candidates) {
            if (trackedTotalBytes <= maxTotalBytes) break
            try {
                fileSystem.delete(candidate.path)
                sizes.remove(candidate.path.name)
                trackedTotalBytes -= candidate.size
            } catch (t: IOException) {
                logger.warn(LOG_TAG, "blob cache eviction failed: ${candidate.path}", t)
            }
        }
    }

    private fun saveBlob(keyBytes: ByteString, valueBytes: ByteString) {
        val sizes = ensureTrackedSizes()
        val path = resolveBlobPath(keyBytes)
        val body = Buffer()
            .writeInt(keyBytes.size)
            .write(keyBytes)
            .write(valueBytes)
            .readByteString()
        val temporary = directory / "${path.name}.${UUID.randomUUID()}$TEMP_SUFFIX"
        fileSystem.createDirectories(directory)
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
        val writtenSize = HASH_END.toLong() + body.size.toLong()
        val previousSize = sizes.put(path.name, writtenSize) ?: 0L
        trackedTotalBytes += writtenSize - previousSize
        if (trackedTotalBytes > maxTotalBytes) evictIfNeeded(protectedPath = path)
    }

    private fun putPending(keyBytes: ByteString, valueBytes: ByteString) {
        pending[keyBytes] = valueBytes
        while (pending.size > MAX_PENDING_ENTRIES) {
            val eldest = pending.entries.firstOrNull()?.key ?: break
            pending.remove(eldest)
        }
    }

    @Synchronized
    override fun insert(key: ByteBuffer, value: ByteBuffer) {
        val keyBytes = key.duplicate().toByteString()
        val valueSize = value.remaining()
        pending.remove(keyBytes)
        try {
            if (valueSize > MAX_VALUE_SIZE) {
                val path = resolveBlobPath(keyBytes)
                fileSystem.delete(path)
                val removedSize = trackedFileSizes?.remove(path.name) ?: 0L
                trackedTotalBytes = (trackedTotalBytes - removedSize).coerceAtLeast(0L)
                logger.warn(LOG_TAG, "blob cache entry dropped: $valueSize bytes exceeds limit")
                return
            }
            val valueBytes = value.duplicate().toByteString()
            saveBlob(keyBytes, valueBytes)
            writtenCount += 1
            writtenBytes += valueSize.toLong()
        } catch (t: IOException) {
            logger.warn(LOG_TAG, "blob cache not written in $directory", t)
        }
    }

    @Synchronized
    override fun retrieve(key: ByteBuffer, value: ByteBuffer): Int {
        val keyBytes = key.duplicate().toByteString()
        val cached = pending[keyBytes] ?: loadBlob(keyBytes)
        if (cached == null) {
            misses += 1
            return 0
        }
        val size = cached.size
        if (size > value.remaining()) {
            putPending(keyBytes, cached)
            return size
        }
        pending.remove(keyBytes)
        value.put(cached.asByteBuffer())
        hits += 1
        loadedBytes += size.toLong()
        return size
    }

    @Synchronized
    fun formatStats(): String {
        return "blobCacheHits=$hits blobCacheMisses=$misses " +
            "blobCacheLoadedBytes=$loadedBytes blobCacheWritten=$writtenCount " +
            "blobCacheWrittenBytes=$writtenBytes blobCacheRefused=$refusedCount"
    }

    private class StoredBlobEntry(
        val path: Path,
        val size: Long,
        val modifiedAtMillis: Long,
    )

    private companion object {
        const val LOG_TAG = "SceneKitEngine"
        const val BLOB_SUFFIX = ".blob"
        const val TEMP_SUFFIX = ".tmp"
        const val MAX_VALUE_SIZE = 8 * 1024 * 1024
        const val MAX_TOTAL_BYTES = 24L * 1024L * 1024L
        const val MAX_PENDING_ENTRIES = 8
        const val PENDING_LOAD_FACTOR = 0.75f
        const val HASH_SIZE = 32
        val MAGIC = "SKBC0001".encodeUtf8()
        val HASH_END = MAGIC.size + HASH_SIZE
        val HEADER_SIZE = HASH_END + Int.SIZE_BYTES
    }
}

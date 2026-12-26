package ru.astrainteractive.scenekit.core.folder.okio

import okio.FileHandle
import okio.FileSystem
import okio.IOException
import okio.Path
import ru.astrainteractive.scenekit.core.folder.api.BundleByteSource
import ru.astrainteractive.scenekit.core.folder.util.withBundleLock

internal class FileHandleBundleSource(
    private val fileSystem: FileSystem,
    private val path: Path,
) : BundleByteSource {
    private val lock = Any()
    private var handle: FileHandle? = null
    private var fallbackBytes: ByteArray? = null
    private var cachedSize: Long? = null

    private fun openBackendLocked() {
        if (handle != null || fallbackBytes != null) return
        val opened = try {
            fileSystem.openReadOnly(path)
        } catch (_: UnsupportedOperationException) {
            null
        } catch (_: IOException) {
            null
        }
        if (opened != null) {
            handle = opened
            cachedSize = opened.size()
            return
        }
        val bytes = fileSystem.read(path) { readByteArray() }
        fallbackBytes = bytes
        cachedSize = bytes.size.toLong()
    }

    private fun readFromHandle(
        fileHandle: FileHandle,
        offset: Long,
        length: Int,
    ): ByteArray {
        val output = ByteArray(length)
        var position = 0
        while (position < length) {
            val read = fileHandle.read(
                fileOffset = offset + position.toLong(),
                array = output,
                arrayOffset = position,
                byteCount = length - position,
            )
            if (read <= 0) throw IOException("Unexpected EOF reading scene bundle at offset ${offset + position}")
            position += read
        }
        return output
    }

    override val size: Long
        get() = withBundleLock(lock) {
            cachedSize?.let { known -> return@withBundleLock known }
            openBackendLocked()
            cachedSize ?: throw IOException("Unable to determine scene bundle size: $path")
        }

    override fun readAt(offset: Long, length: Int): ByteArray {
        if (length == 0) return ByteArray(0)
        if (offset < 0L || length < 0) {
            throw IOException("Invalid scene bundle read range: offset=$offset length=$length")
        }
        return withBundleLock(lock) {
            openBackendLocked()
            val total = cachedSize ?: throw IOException("Scene bundle size unavailable: $path")
            val end = offset + length.toLong()
            if (end < offset || end > total) {
                throw IOException("Scene bundle read out of bounds: offset=$offset length=$length size=$total")
            }
            val currentHandle = handle
            if (currentHandle != null) {
                readFromHandle(
                    fileHandle = currentHandle,
                    offset = offset,
                    length = length,
                )
            } else {
                val bytes = fallbackBytes ?: throw IOException("Scene bundle source closed: $path")
                bytes.copyOfRange(offset.toInt(), end.toInt())
            }
        }
    }

    override fun close() {
        withBundleLock(lock) {
            val currentHandle = handle
            handle = null
            fallbackBytes = null
            currentHandle?.close()
        }
    }
}

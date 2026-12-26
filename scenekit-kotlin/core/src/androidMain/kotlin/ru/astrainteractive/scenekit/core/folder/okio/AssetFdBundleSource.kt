package ru.astrainteractive.scenekit.core.folder.okio

import android.content.res.AssetFileDescriptor
import android.content.res.AssetManager
import android.system.ErrnoException
import android.system.Os
import android.system.OsConstants
import okio.IOException
import ru.astrainteractive.scenekit.core.folder.api.BundleByteSource
import java.util.concurrent.locks.ReentrantReadWriteLock

internal class AssetFdBundleSource(
    private val assets: AssetManager,
    private val assetPath: String,
    initialDescriptor: AssetFileDescriptor? = null,
) : BundleByteSource {
    private val lock = ReentrantReadWriteLock()
    private var descriptor: AssetFileDescriptor? = initialDescriptor
    private var cachedSize: Long? = initialDescriptor?.length

    private fun acquireOpenDescriptorReadLocked(): AssetFileDescriptor {
        lock.readLock().lock()
        val current = descriptor
        if (current != null) return current
        lock.readLock().unlock()
        lock.writeLock().lock()
        try {
            val existing = descriptor
            val opened = if (existing != null) {
                existing
            } else {
                val created = assets.openFd(assetPath)
                descriptor = created
                cachedSize = created.length
                created
            }
            lock.readLock().lock()
            return opened
        } finally {
            lock.writeLock().unlock()
        }
    }

    override val size: Long
        get() {
            cachedSize?.let { known -> return known }
            val afd = acquireOpenDescriptorReadLocked()
            return try {
                afd.length
            } finally {
                lock.readLock().unlock()
            }
        }

    override fun readAt(offset: Long, length: Int): ByteArray {
        if (length == 0) return ByteArray(0)
        if (offset < 0L || length < 0) {
            throw IOException("Invalid asset bundle read range: offset=$offset length=$length")
        }
        val afd = acquireOpenDescriptorReadLocked()
        try {
            val total = afd.length
            val end = offset + length.toLong()
            if (end < offset || end > total) {
                throw IOException("Asset bundle read out of bounds: offset=$offset length=$length size=$total")
            }
            val output = ByteArray(length)
            val fd = afd.fileDescriptor
            val baseOffset = afd.startOffset + offset
            var position = 0
            while (position < length) {
                val read = try {
                    Os.pread(
                        fd,
                        output,
                        position,
                        length - position,
                        baseOffset + position.toLong(),
                    )
                } catch (t: ErrnoException) {
                    if (t.errno == OsConstants.EINTR) continue
                    throw IOException("Os.pread failed on asset $assetPath: ${t.message}", t)
                }
                if (read <= 0) {
                    throw IOException("Unexpected EOF reading asset bundle $assetPath at offset ${offset + position}")
                }
                position += read
            }
            return output
        } finally {
            lock.readLock().unlock()
        }
    }

    override fun close() {
        lock.writeLock().lock()
        try {
            val current = descriptor
            descriptor = null
            current?.close()
        } finally {
            lock.writeLock().unlock()
        }
    }
}

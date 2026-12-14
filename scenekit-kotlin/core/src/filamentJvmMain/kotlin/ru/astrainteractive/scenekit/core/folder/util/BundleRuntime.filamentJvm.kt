package ru.astrainteractive.scenekit.core.folder.util

import okio.IOException
import uniffi.sk_ffi.SkException
import uniffi.sk_ffi.decompressZstd

internal actual fun decompressBundleZstd(compressed: ByteArray, uncompressedSize: Int): ByteArray {
    return try {
        decompressZstd(compressed, uncompressedSize.toUInt())
    } catch (t: SkException) {
        throw IOException("Failed to decompress scene bundle stream: ${t.message}", t)
    }
}

internal actual fun <T> withBundleLock(lock: Any, block: () -> T): T = synchronized(lock, block)

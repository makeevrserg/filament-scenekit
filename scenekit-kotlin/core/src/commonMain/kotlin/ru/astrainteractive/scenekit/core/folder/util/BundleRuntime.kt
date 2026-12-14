package ru.astrainteractive.scenekit.core.folder.util

internal expect fun decompressBundleZstd(compressed: ByteArray, uncompressedSize: Int): ByteArray

internal expect fun <T> withBundleLock(lock: Any, block: () -> T): T

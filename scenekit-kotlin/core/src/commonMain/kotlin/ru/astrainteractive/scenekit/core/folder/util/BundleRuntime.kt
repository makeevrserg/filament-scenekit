package ru.astrainteractive.scenekit.core.folder.util

internal expect fun decompressBundleZstd(compressed: ByteArray, uncompressedSize: Int): ByteArray

package ru.astrainteractive.scenekit.core.folder.api

internal interface BundleByteSource : AutoCloseable {
    val size: Long

    fun readAt(offset: Long, length: Int): ByteArray
}

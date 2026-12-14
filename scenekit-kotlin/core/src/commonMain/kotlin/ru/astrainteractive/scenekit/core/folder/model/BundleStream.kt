package ru.astrainteractive.scenekit.core.folder.model

internal data class BundleStream(
    val compression: BundleCompression,
    val dataOffset: Long,
    val compressedLength: Int,
    val uncompressedLength: Int,
)

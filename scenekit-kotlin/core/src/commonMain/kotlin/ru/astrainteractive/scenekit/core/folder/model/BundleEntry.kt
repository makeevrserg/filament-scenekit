package ru.astrainteractive.scenekit.core.folder.model

internal data class BundleEntry(
    val path: String,
    val streamIndex: Int,
    val offset: Int,
    val length: Int,
)

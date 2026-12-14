package ru.astrainteractive.scenekit.core.folder.model

internal data class BundleIndex(
    val streams: List<BundleStream>,
    val entries: Map<String, BundleEntry>,
)

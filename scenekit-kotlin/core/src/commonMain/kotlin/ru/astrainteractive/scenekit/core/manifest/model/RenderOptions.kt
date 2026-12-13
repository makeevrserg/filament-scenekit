package ru.astrainteractive.scenekit.core.manifest.model

internal data class RenderOptions(val overrides: Map<String, String>) {
    companion object {
        val EMPTY: RenderOptions = RenderOptions(emptyMap())
    }
}

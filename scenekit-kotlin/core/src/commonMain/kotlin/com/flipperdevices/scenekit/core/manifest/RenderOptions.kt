package com.flipperdevices.scenekit.core.manifest

internal class RenderOptions(private val overrides: Map<String, String> = emptyMap()) {
    val sphereFullRings: Boolean get() = flag("spherering")
    val flipV: Boolean get() = flag("flipv")
    val drawClonerSources: Boolean get() = flag("sources")

    val debug: Boolean get() = flag("debug")
    val skippedMaterials: Set<String> get() = overrides["skipmat"]?.split(",")?.toSet().orEmpty()
    val noIndirectLight: Boolean get() = flag("noibl")
    val noFog: Boolean get() = flag("nofog")

    fun lightScale(id: String): Float = number("lightscale.$id") ?: 1f

    fun number(key: String): Float? = overrides[key]?.toFloatOrNull()

    fun withPrefix(prefix: String): Map<String, String> =
        overrides.filterKeys { it.startsWith(prefix) }.mapKeys { it.key.removePrefix(prefix) }

    private fun flag(key: String): Boolean = overrides[key]?.let { it == "1" || it.equals("true", ignoreCase = true) } ?: false
}

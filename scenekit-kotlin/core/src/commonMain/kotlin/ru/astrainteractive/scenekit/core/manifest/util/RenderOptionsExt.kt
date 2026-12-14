package ru.astrainteractive.scenekit.core.manifest.util

import ru.astrainteractive.scenekit.core.manifest.model.MotionMode
import ru.astrainteractive.scenekit.core.manifest.model.RenderOptions

private fun RenderOptions.hasFlag(key: String): Boolean {
    val raw = overrides[key] ?: return false
    return raw == "1" || raw.equals("true", ignoreCase = true)
}

internal val RenderOptions.isSphereFullRings: Boolean
    get() = hasFlag("spherering")

internal val RenderOptions.isFlipV: Boolean
    get() = hasFlag("flipv")

internal val RenderOptions.isDrawClonerSources: Boolean
    get() = hasFlag("sources")

internal val RenderOptions.isDebug: Boolean
    get() = hasFlag("debug")

internal val RenderOptions.skippedMaterials: Set<String>
    get() = overrides["skipmat"]
        ?.split(",")
        ?.toSet()
        .orEmpty()

internal val RenderOptions.isIndirectLightDisabled: Boolean
    get() = hasFlag("noibl")

internal val RenderOptions.motionMode: MotionMode
    get() = when (overrides["motion"]) {
        "cpu" -> MotionMode.CPU
        "pass" -> MotionMode.PASS
        else -> MotionMode.VERTEX
    }

internal val RenderOptions.isFogDisabled: Boolean
    get() = hasFlag("nofog")

internal fun RenderOptions.findNumber(key: String): Float? = overrides[key]?.toFloatOrNull()

internal fun RenderOptions.resolveLightScale(id: String): Float = findNumber("lightscale.$id") ?: 1f

internal fun RenderOptions.filterByPrefix(prefix: String): Map<String, String> {
    return overrides
        .filterKeys { key -> key.startsWith(prefix) }
        .mapKeys { entry -> entry.key.removePrefix(prefix) }
}

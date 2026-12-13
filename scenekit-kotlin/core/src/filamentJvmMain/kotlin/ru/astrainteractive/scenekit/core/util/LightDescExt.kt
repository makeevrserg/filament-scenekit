package ru.astrainteractive.scenekit.core.util

import com.google.android.filament.LightManager
import ru.astrainteractive.scenekit.core.manifest.model.RenderOptions
import ru.astrainteractive.scenekit.core.manifest.util.findNumber
import sceneapi.v1.LightDesc
import sceneapi.v1.LightType

internal fun LightDesc.toFilamentLightType(): LightManager.Type {
    return when (light_type) {
        LightType.LIGHT_TYPE_POINT -> LightManager.Type.POINT
        LightType.LIGHT_TYPE_SPOT -> LightManager.Type.SPOT
        LightType.LIGHT_TYPE_DIRECTIONAL -> LightManager.Type.DIRECTIONAL
    }
}

internal fun LightDesc.shouldCastShadows(options: RenderOptions): Boolean {
    val override = options.findNumber("lightshadow.$id")
    if (override != null) return override > 0f
    return cast_shadows
}

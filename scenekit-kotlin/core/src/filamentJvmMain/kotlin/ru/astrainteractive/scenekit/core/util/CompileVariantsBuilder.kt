package ru.astrainteractive.scenekit.core.util

import com.google.android.filament.LightManager
import com.google.android.filament.Material
import com.google.android.filament.View
import ru.astrainteractive.scenekit.core.material.model.CompileVariants
import sceneapi.v1.Frame
import sceneapi.v1.LightDesc
import sceneapi.v1.SceneDescription

private fun buildLightingMask(hasDirectional: Boolean, hasDynamic: Boolean): Int {
    val directional = if (hasDirectional) Material.UserVariantFilterBit.DIRECTIONAL_LIGHTING else 0
    val dynamic = if (hasDynamic) Material.UserVariantFilterBit.DYNAMIC_LIGHTING else 0
    return directional or dynamic
}

internal fun buildCompileVariants(
    view: View,
    description: SceneDescription,
    frame: Frame,
    sceneLights: List<LightDesc>,
    castsShadows: Boolean,
): CompileVariants {
    val firstVisible = frame.node_visible.toByteArray()
    val firstLights = description.nodes
        .withIndex()
        .filter { indexed -> indexed.index < firstVisible.size && firstVisible[indexed.index].toInt() != 0 }
        .mapNotNull { indexed -> indexed.value.light?.let(description.lights::getOrNull) }
    val firstDirCount = firstLights.count { light -> light.toFilamentLightType() == LightManager.Type.DIRECTIONAL }
    val firstDirectional = firstDirCount > 0
    val firstExtraDirectional = firstDirCount > 1
    val firstDynamic = firstLights.size > firstDirCount
    val sceneDirCount = sceneLights.count { light -> light.toFilamentLightType() == LightManager.Type.DIRECTIONAL }
    val sceneDirectional = sceneDirCount > 0
    val sceneExtraDirectional = sceneDirCount > 1
    val sceneDynamic = sceneLights.size > sceneDirCount
    val receivesShadows = view.isShadowingEnabled && castsShadows
    val hasSsr = view.screenSpaceReflectionsOptions.enabled
    val sharedFlags = listOfNotNull(
        Material.UserVariantFilterBit.SHADOW_RECEIVER.takeIf { receivesShadows },
        Material.UserVariantFilterBit.VSM.takeIf { receivesShadows && view.shadowType == View.ShadowType.VSM },
        Material.UserVariantFilterBit.FOG.takeIf { view.fogOptions.enabled },
        Material.UserVariantFilterBit.SSR.takeIf { hasSsr },
    ).fold(0, Int::or)
    val sceneLighting = buildLightingMask(sceneDirectional, sceneDynamic)
    val firstLighting = buildLightingMask(firstDirectional, firstDynamic)
    return CompileVariants(
        firstDirectional = firstDirectional,
        firstExtraDirectional = firstExtraDirectional,
        firstDynamic = firstDynamic,
        sceneDirectional = sceneDirectional,
        sceneExtraDirectional = sceneExtraDirectional,
        sceneDynamic = sceneDynamic,
        receivesShadows = receivesShadows,
        hasSsr = hasSsr,
        fallbackSceneMask = sharedFlags or sceneLighting,
        fallbackFirstFrameMask = sharedFlags or firstLighting,
    )
}

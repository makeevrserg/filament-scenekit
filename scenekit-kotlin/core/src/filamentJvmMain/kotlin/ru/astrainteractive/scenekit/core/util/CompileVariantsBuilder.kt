package ru.astrainteractive.scenekit.core.util

import com.google.android.filament.LightManager
import com.google.android.filament.Material
import com.google.android.filament.View
import ru.astrainteractive.scenekit.core.material.model.CompileVariants
import sceneapi.v1.Frame
import sceneapi.v1.LightDesc
import sceneapi.v1.SceneDescription

private fun selectLightingVariants(lights: List<LightDesc>): Int {
    val directionalCount = lights.count { light -> light.toFilamentLightType() == LightManager.Type.DIRECTIONAL }
    val hasPositionalLights = lights.size > directionalCount
    val variants = listOfNotNull(
        Material.UserVariantFilterBit.DIRECTIONAL_LIGHTING.takeIf { directionalCount > 0 },
        Material.UserVariantFilterBit.DYNAMIC_LIGHTING.takeIf { hasPositionalLights },
    )
    return variants.fold(0, Int::or)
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
    val lighting = selectLightingVariants(sceneLights)
    val receivesShadows = view.isShadowingEnabled && castsShadows
    val hasSsr = view.screenSpaceReflectionsOptions.enabled
    val variants = listOfNotNull(
        Material.UserVariantFilterBit.SHADOW_RECEIVER.takeIf { receivesShadows },
        Material.UserVariantFilterBit.VSM.takeIf { receivesShadows && view.shadowType == View.ShadowType.VSM },
        Material.UserVariantFilterBit.FOG.takeIf { view.fogOptions.enabled },
        Material.UserVariantFilterBit.SSR.takeIf { hasSsr },
    )
    val hasAmbientOcclusion = view.ambientOcclusionOptions.enabled
    val hasMotionVectors = view.temporalAntiAliasingOptions.enabled
    val hasDepthPass = receivesShadows || hasAmbientOcclusion || hasMotionVectors
    val sceneVariants = variants.fold(lighting, Int::or)
    val firstLighting = selectLightingVariants(firstLights)
    val laterLighting = lighting and firstLighting.inv()
    val fog = if (view.fogOptions.enabled) Material.UserVariantFilterBit.FOG else 0
    val depthVariants = Material.UserVariantFilterBit.VSM or Material.UserVariantFilterBit.SSR
    return CompileVariants(
        scene = sceneVariants,
        firstFrame = sceneVariants and laterLighting.inv(),
        firstFrameConstants = firstLighting or fog,
        firstFrameDepth = sceneVariants.and(depthVariants).takeIf { hasDepthPass || hasSsr },
    )
}

package ru.astrainteractive.scenekit.core.util

import cnames.structs.SKFStage
import kotlinx.cinterop.CPointer
import kotlinx.cinterop.useContents
import okio.ByteString
import ru.astrainteractive.scenekit.core.material.model.CompileVariants
import ru.astrainteractive.scenekit.filamentapple.SKFVariantDirectionalLighting
import ru.astrainteractive.scenekit.filamentapple.SKFVariantDynamicLighting
import ru.astrainteractive.scenekit.filamentapple.SKFVariantFog
import ru.astrainteractive.scenekit.filamentapple.SKFVariantShadowReceiver
import ru.astrainteractive.scenekit.filamentapple.SKFVariantSsr
import ru.astrainteractive.scenekit.filamentapple.SKFVariantVsm
import ru.astrainteractive.scenekit.filamentapple.skf_stage_view_flags
import sceneapi.v1.LightDesc
import sceneapi.v1.LightType
import sceneapi.v1.NodeDesc
import sceneapi.v1.SceneDescription

private fun selectLightingVariants(lights: List<LightDesc>): UInt {
    val directionalCount = lights.count { light -> light.light_type == LightType.LIGHT_TYPE_DIRECTIONAL }
    val hasPositionalLights = lights.size > directionalCount
    val variants = listOfNotNull(
        SKFVariantDirectionalLighting.takeIf { directionalCount > 0 },
        SKFVariantDynamicLighting.takeIf { hasPositionalLights },
    )
    return variants.fold(0u, UInt::or)
}

internal fun buildCompileVariants(
    stage: CPointer<SKFStage>,
    description: SceneDescription,
    firstVisible: ByteString,
    sceneLights: List<LightDesc>,
    castsShadows: Boolean,
): CompileVariants {
    val firstLights = description.nodes
        .filterIndexed { index, _ -> index < firstVisible.size && firstVisible[index].toInt() != 0 }
        .mapNotNull(NodeDesc::light)
        .mapNotNull(description.lights::getOrNull)
    return skf_stage_view_flags(stage).useContents {
        val lighting = selectLightingVariants(sceneLights)
        val receivesShadows = shadowing && castsShadows
        val variants = listOfNotNull(
            SKFVariantShadowReceiver.takeIf { receivesShadows },
            SKFVariantVsm.takeIf { receivesShadows && vsm },
            SKFVariantFog.takeIf { fog },
            SKFVariantSsr.takeIf { ssr },
        )
        val sceneVariants = variants.fold(lighting, UInt::or)
        val firstLighting = selectLightingVariants(firstLights)
        val laterLighting = lighting and firstLighting.inv()
        val fogVariant = if (fog) SKFVariantFog else 0u
        CompileVariants(
            scene = sceneVariants,
            firstFrame = sceneVariants and laterLighting.inv(),
            firstFrameConstants = firstLighting or fogVariant,
        )
    }
}

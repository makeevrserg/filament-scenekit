package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFStage
import kotlinx.cinterop.CPointer
import kotlinx.cinterop.useContents
import okio.ByteString
import ru.astrainteractive.scenekit.filamentapple.SKFVariantDirectionalLighting
import ru.astrainteractive.scenekit.filamentapple.SKFVariantDynamicLighting
import ru.astrainteractive.scenekit.filamentapple.SKFVariantFog
import ru.astrainteractive.scenekit.filamentapple.SKFVariantShadowReceiver
import ru.astrainteractive.scenekit.filamentapple.SKFVariantSsr
import ru.astrainteractive.scenekit.filamentapple.SKFVariantVsm
import ru.astrainteractive.scenekit.filamentapple.skf_stage_view_flags
import sceneapi.v1.LightDesc
import sceneapi.v1.LightType
import sceneapi.v1.SceneDescription

internal class CompileVariants(
    val scene: UInt,
    val firstFrame: UInt,
    val firstFrameConstants: UInt,
    val firstFrameDepth: UInt?,
) {
    companion object {
        private val DIRECTIONAL = SKFVariantDirectionalLighting
        private val DYNAMIC = SKFVariantDynamicLighting
        private val SHADOW_RECEIVER = SKFVariantShadowReceiver
        private val VSM = SKFVariantVsm
        private val FOG = SKFVariantFog
        private val SSR = SKFVariantSsr

        fun build(
            stage: CPointer<SKFStage>,
            description: SceneDescription,
            firstVisible: ByteString,
            sceneLights: List<LightDesc>,
            castsShadows: Boolean,
        ): CompileVariants {
            val firstLights = description.nodes.withIndex().mapNotNull { (index, node) ->
                val isVisible = index < firstVisible.size && firstVisible[index].toInt() != 0
                node.light?.takeIf { isVisible }?.let(description.lights::getOrNull)
            }
            return skf_stage_view_flags(stage).useContents {
                val lighting = selectLightingVariants(sceneLights)
                val receivesShadows = shadowing && castsShadows
                var scene = lighting
                if (receivesShadows) scene = scene or SHADOW_RECEIVER
                if (receivesShadows && vsm) scene = scene or VSM
                if (fog) scene = scene or FOG
                if (ssr) scene = scene or SSR
                val hasDepthPass = receivesShadows || ambientOcclusion || temporalAntiAliasing
                val firstLighting = selectLightingVariants(firstLights)
                val laterLighting = lighting and firstLighting.inv()
                val fogVariant = if (fog) FOG else 0u
                CompileVariants(
                    scene = scene,
                    firstFrame = scene and laterLighting.inv(),
                    firstFrameConstants = firstLighting or fogVariant,
                    firstFrameDepth = if (hasDepthPass || ssr) scene and (VSM or SSR) else null,
                )
            }
        }

        private fun selectLightingVariants(lights: List<LightDesc>): UInt {
            val directional = lights.count { light -> light.light_type == LightType.LIGHT_TYPE_DIRECTIONAL }
            var variants = 0u
            if (directional > 0) variants = variants or DIRECTIONAL
            if (lights.size > directional) variants = variants or DYNAMIC
            return variants
        }
    }
}

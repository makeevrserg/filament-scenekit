package ru.astrainteractive.scenekit.sample.compose.shared.controls.composable

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import ru.astrainteractive.scenekit.core.model.RenderSettings
import ru.astrainteractive.scenekit.sample.compose.shared.controls.util.toLabelResource
import ru.astrainteractive.scenekit.sample.compose.shared.resources.Res
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_anti_aliasing_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_bloom_levels_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_bloom_quality_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_bloom_resolution_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_bloom_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_dithering_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_dynamic_resolution_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_fog_ibl_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_fog_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_hdr_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_homogeneous_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_lens_flare_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_max_scale_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_min_scale_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_msaa_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_option_every_frame_label
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_option_scene_label
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_post_processing_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_quality_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_render_scale_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_shadows_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_sharpness_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_ssao_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_taa_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_target_fps_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_upscaling_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_vignette_title
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SceneQuality
import ru.astrainteractive.scenekit.sample.compose.shared.scene.util.findSceneQuality
import ru.astrainteractive.scenekit.sample.compose.shared.scene.util.toRenderSettings
import ru.astrainteractive.scenekit.sample.compose.shared.util.asComposableString

private const val MIN_SCALE_PERCENT = 25
private val ToggleOptions = listOf(null, true, false)
private val AntiAliasingOptions = listOf(null) + RenderSettings.AntiAliasing.entries
private val MsaaOptions = listOf(null) + RenderSettings.MSAA_SAMPLES
private val ShadowsOptions = listOf(null) + RenderSettings.Shadows.entries
private val LevelOptions = listOf(null) + RenderSettings.Level.entries
private val BloomResolutionOptions = listOf(null, 64, 128, 256, 512)
private val BloomLevelOptions = listOf(null, 3, 4, 5, 6)
private val FrameRateOptions = listOf(null) +
    (RenderSettings.TARGET_FPS + listOfNotNull(RenderSettings.BATTERY_SAVER.targetFps)).distinct().sorted()

private fun LazyListScope.smoothingSettingsItems(
    quality: RenderSettings.Quality,
    onQualityChange: (RenderSettings.Quality) -> Unit
) {
    item {
        SettingOptionsComposable(
            title = Res.string.controls_anti_aliasing_title.asComposableString(),
            options = AntiAliasingOptions,
            selectedOption = quality.antiAliasing,
            optionLabel = { option -> option.toLabelResource().asComposableString() },
            onOptionSelect = { option -> onQualityChange.invoke(quality.copy(antiAliasing = option)) }
        )
    }
    item {
        SettingOptionsComposable(
            title = Res.string.controls_msaa_title.asComposableString(),
            options = MsaaOptions,
            selectedOption = quality.msaaSamples,
            optionLabel = { option ->
                option?.toString() ?: Res.string.controls_option_scene_label.asComposableString()
            },
            onOptionSelect = { option -> onQualityChange.invoke(quality.copy(msaaSamples = option)) }
        )
    }
    item {
        SettingOptionsComposable(
            title = Res.string.controls_taa_title.asComposableString(),
            options = ToggleOptions,
            selectedOption = quality.taa,
            optionLabel = { option -> option.toLabelResource().asComposableString() },
            onOptionSelect = { option -> onQualityChange.invoke(quality.copy(taa = option)) }
        )
    }
}

private fun LazyListScope.lightSettingsItems(
    quality: RenderSettings.Quality,
    onQualityChange: (RenderSettings.Quality) -> Unit
) {
    item {
        SettingOptionsComposable(
            title = Res.string.controls_shadows_title.asComposableString(),
            options = ShadowsOptions,
            selectedOption = quality.shadows,
            optionLabel = { option -> option.toLabelResource().asComposableString() },
            onOptionSelect = { option -> onQualityChange.invoke(quality.copy(shadows = option)) }
        )
    }
    item {
        SettingOptionsComposable(
            title = Res.string.controls_ssao_title.asComposableString(),
            options = ToggleOptions,
            selectedOption = quality.ssao,
            optionLabel = { option -> option.toLabelResource().asComposableString() },
            onOptionSelect = { option -> onQualityChange.invoke(quality.copy(ssao = option)) }
        )
    }
    item {
        SettingOptionsComposable(
            title = Res.string.controls_fog_title.asComposableString(),
            options = ToggleOptions,
            selectedOption = quality.fog,
            optionLabel = { option -> option.toLabelResource().asComposableString() },
            onOptionSelect = { option -> onQualityChange.invoke(quality.copy(fog = option)) }
        )
    }
    item {
        SettingOptionsComposable(
            title = Res.string.controls_fog_ibl_title.asComposableString(),
            options = ToggleOptions,
            selectedOption = quality.fogColorFromIbl,
            optionLabel = { option -> option.toLabelResource().asComposableString() },
            onOptionSelect = { option -> onQualityChange.invoke(quality.copy(fogColorFromIbl = option)) }
        )
    }
}

private fun LazyListScope.bloomSettingsItems(
    quality: RenderSettings.Quality,
    onQualityChange: (RenderSettings.Quality) -> Unit
) {
    val bloom = quality.bloomOptions ?: RenderSettings.Bloom.DEFAULT
    val onBloomChange = { bloomOptions: RenderSettings.Bloom ->
        val changedOptions = bloomOptions.takeIf { options -> options != RenderSettings.Bloom.DEFAULT }
        onQualityChange.invoke(quality.copy(bloomOptions = changedOptions))
    }
    item {
        SettingOptionsComposable(
            title = Res.string.controls_bloom_title.asComposableString(),
            options = ToggleOptions,
            selectedOption = quality.bloom,
            optionLabel = { option -> option.toLabelResource().asComposableString() },
            onOptionSelect = { option -> onQualityChange.invoke(quality.copy(bloom = option)) }
        )
    }
    item {
        SettingOptionsComposable(
            title = Res.string.controls_bloom_resolution_title.asComposableString(),
            options = BloomResolutionOptions,
            selectedOption = bloom.resolution,
            optionLabel = { option ->
                option?.toString() ?: Res.string.controls_option_scene_label.asComposableString()
            },
            onOptionSelect = { option -> onBloomChange.invoke(bloom.copy(resolution = option)) }
        )
    }
    item {
        SettingOptionsComposable(
            title = Res.string.controls_bloom_levels_title.asComposableString(),
            options = BloomLevelOptions,
            selectedOption = bloom.levels,
            optionLabel = { option ->
                option?.toString() ?: Res.string.controls_option_scene_label.asComposableString()
            },
            onOptionSelect = { option -> onBloomChange.invoke(bloom.copy(levels = option)) }
        )
    }
    item {
        SettingOptionsComposable(
            title = Res.string.controls_bloom_quality_title.asComposableString(),
            options = LevelOptions,
            selectedOption = bloom.quality,
            optionLabel = { option -> option.toLabelResource().asComposableString() },
            onOptionSelect = { option -> onBloomChange.invoke(bloom.copy(quality = option)) }
        )
    }
    item {
        SettingOptionsComposable(
            title = Res.string.controls_lens_flare_title.asComposableString(),
            options = ToggleOptions,
            selectedOption = bloom.lensFlare,
            optionLabel = { option -> option.toLabelResource().asComposableString() },
            onOptionSelect = { option -> onBloomChange.invoke(bloom.copy(lensFlare = option)) }
        )
    }
}

private fun LazyListScope.imageSettingsItems(
    quality: RenderSettings.Quality,
    onQualityChange: (RenderSettings.Quality) -> Unit
) {
    item {
        SettingOptionsComposable(
            title = Res.string.controls_post_processing_title.asComposableString(),
            options = ToggleOptions,
            selectedOption = quality.postProcessing,
            optionLabel = { option -> option.toLabelResource().asComposableString() },
            onOptionSelect = { option -> onQualityChange.invoke(quality.copy(postProcessing = option)) }
        )
    }
    item {
        SettingOptionsComposable(
            title = Res.string.controls_hdr_title.asComposableString(),
            options = LevelOptions,
            selectedOption = quality.hdrColorBuffer,
            optionLabel = { option -> option.toLabelResource().asComposableString() },
            onOptionSelect = { option -> onQualityChange.invoke(quality.copy(hdrColorBuffer = option)) }
        )
    }
    item {
        SettingOptionsComposable(
            title = Res.string.controls_dithering_title.asComposableString(),
            options = ToggleOptions,
            selectedOption = quality.dithering,
            optionLabel = { option -> option.toLabelResource().asComposableString() },
            onOptionSelect = { option -> onQualityChange.invoke(quality.copy(dithering = option)) }
        )
    }
    item {
        SettingOptionsComposable(
            title = Res.string.controls_vignette_title.asComposableString(),
            options = ToggleOptions,
            selectedOption = quality.vignette,
            optionLabel = { option -> option.toLabelResource().asComposableString() },
            onOptionSelect = { option -> onQualityChange.invoke(quality.copy(vignette = option)) }
        )
    }
}

@Composable
private fun DynamicResolutionOptionsComposable(
    resolution: RenderSettings.DynamicResolution,
    onDynamicResolutionChange: (RenderSettings.DynamicResolution?) -> Unit,
    modifier: Modifier = Modifier
) {
    Column(
        modifier = modifier,
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        SettingScaleComposable(
            title = Res.string.controls_min_scale_title.asComposableString(),
            value = resolution.minScale,
            minPercent = MIN_SCALE_PERCENT,
            onValueChange = { scale ->
                onDynamicResolutionChange.invoke(
                    resolution.copy(minScale = scale, maxScale = maxOf(scale, resolution.maxScale))
                )
            }
        )
        SettingScaleComposable(
            title = Res.string.controls_max_scale_title.asComposableString(),
            value = resolution.maxScale,
            minPercent = MIN_SCALE_PERCENT,
            onValueChange = { scale ->
                onDynamicResolutionChange.invoke(
                    resolution.copy(minScale = minOf(scale, resolution.minScale), maxScale = scale)
                )
            }
        )
        SettingScaleComposable(
            title = Res.string.controls_sharpness_title.asComposableString(),
            value = resolution.sharpness,
            minPercent = 0,
            onValueChange = { sharpness ->
                onDynamicResolutionChange.invoke(resolution.copy(sharpness = sharpness))
            }
        )
        SettingOptionsComposable(
            title = Res.string.controls_homogeneous_title.asComposableString(),
            options = listOf(true, false),
            selectedOption = resolution.homogeneousScaling,
            optionLabel = { option -> option.toLabelResource().asComposableString() },
            onOptionSelect = { option ->
                onDynamicResolutionChange.invoke(resolution.copy(homogeneousScaling = option))
            }
        )
        SettingOptionsComposable(
            title = Res.string.controls_upscaling_title.asComposableString(),
            options = RenderSettings.Level.entries,
            selectedOption = resolution.quality,
            optionLabel = { option -> option.toLabelResource().asComposableString() },
            onOptionSelect = { option -> onDynamicResolutionChange.invoke(resolution.copy(quality = option)) }
        )
    }
}

@Composable
private fun DynamicResolutionSettingsComposable(
    dynamicResolution: RenderSettings.DynamicResolution?,
    onDynamicResolutionChange: (RenderSettings.DynamicResolution?) -> Unit,
    modifier: Modifier = Modifier
) {
    val resolution = dynamicResolution ?: RenderSettings.DynamicResolution.DEFAULT
    Column(modifier = modifier) {
        SettingOptionsComposable(
            title = Res.string.controls_dynamic_resolution_title.asComposableString(),
            options = ToggleOptions,
            selectedOption = dynamicResolution?.enabled,
            optionLabel = { option -> option.toLabelResource().asComposableString() },
            onOptionSelect = { option ->
                onDynamicResolutionChange.invoke(option?.let { isEnabled -> resolution.copy(enabled = isEnabled) })
            }
        )
        AnimatedVisibility(visible = dynamicResolution?.enabled == true) {
            DynamicResolutionOptionsComposable(
                resolution = resolution,
                onDynamicResolutionChange = onDynamicResolutionChange,
                modifier = Modifier.padding(top = 12.dp)
            )
        }
    }
}

@Composable
private fun PresetSettingComposable(
    renderSettings: RenderSettings,
    onRenderSettingsChange: (RenderSettings) -> Unit,
    modifier: Modifier = Modifier
) {
    SettingOptionsComposable(
        title = Res.string.controls_quality_title.asComposableString(),
        options = SceneQuality.entries,
        selectedOption = renderSettings.findSceneQuality(),
        optionLabel = { option -> option?.toLabelResource()?.asComposableString().orEmpty() },
        onOptionSelect = { option ->
            option?.let { quality -> onRenderSettingsChange.invoke(quality.toRenderSettings()) }
        },
        modifier = modifier
    )
}

@Composable
private fun FrameRateSettingComposable(
    renderSettings: RenderSettings,
    onRenderSettingsChange: (RenderSettings) -> Unit,
    modifier: Modifier = Modifier
) {
    SettingOptionsComposable(
        title = Res.string.controls_target_fps_title.asComposableString(),
        options = FrameRateOptions,
        selectedOption = renderSettings.targetFps,
        optionLabel = { option ->
            option?.toString() ?: Res.string.controls_option_every_frame_label.asComposableString()
        },
        onOptionSelect = { option -> onRenderSettingsChange.invoke(renderSettings.copy(targetFps = option)) },
        modifier = modifier
    )
}

internal fun LazyListScope.graphicsSettingsItems(
    renderSettings: RenderSettings,
    onRenderSettingsChange: (RenderSettings) -> Unit
) {
    val onQualityChange = { quality: RenderSettings.Quality ->
        onRenderSettingsChange.invoke(renderSettings.copy(quality = quality))
    }
    item {
        PresetSettingComposable(renderSettings = renderSettings, onRenderSettingsChange = onRenderSettingsChange)
    }
    item {
        SettingScaleComposable(
            title = Res.string.controls_render_scale_title.asComposableString(),
            value = renderSettings.renderScale,
            minPercent = MIN_SCALE_PERCENT,
            onValueChange = { scale -> onRenderSettingsChange.invoke(renderSettings.copy(renderScale = scale)) }
        )
    }
    item {
        FrameRateSettingComposable(renderSettings = renderSettings, onRenderSettingsChange = onRenderSettingsChange)
    }
    item {
        DynamicResolutionSettingsComposable(
            dynamicResolution = renderSettings.dynamicResolution,
            onDynamicResolutionChange = { dynamicResolution ->
                onRenderSettingsChange.invoke(renderSettings.copy(dynamicResolution = dynamicResolution))
            }
        )
    }
    smoothingSettingsItems(quality = renderSettings.quality, onQualityChange = onQualityChange)
    lightSettingsItems(quality = renderSettings.quality, onQualityChange = onQualityChange)
    bloomSettingsItems(quality = renderSettings.quality, onQualityChange = onQualityChange)
    imageSettingsItems(quality = renderSettings.quality, onQualityChange = onQualityChange)
}

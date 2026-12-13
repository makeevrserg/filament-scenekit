package ru.astrainteractive.scenekit.compose.scene.composable

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import ru.astrainteractive.scenekit.core.filament.SceneKitScene

@Composable
internal expect fun SceneSurfaceComposable(
    scene: SceneKitScene?,
    frameHeightPixels: Int,
    isVisible: Boolean,
    modifier: Modifier,
)

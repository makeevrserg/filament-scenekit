package ru.astrainteractive.scenekit.compose.scene.shared.model

import androidx.compose.ui.geometry.Rect

internal data class SceneSharedRenderFrame(
    val rect: Rect,
    val cornerRadiusPx: Float,
    val alpha: Float,
)

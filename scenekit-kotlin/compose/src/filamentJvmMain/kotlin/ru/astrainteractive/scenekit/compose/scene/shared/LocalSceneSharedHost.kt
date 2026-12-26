package ru.astrainteractive.scenekit.compose.scene.shared

import androidx.compose.runtime.ProvidableCompositionLocal
import androidx.compose.runtime.staticCompositionLocalOf

public val LocalSceneSharedHost: ProvidableCompositionLocal<SceneSharedHostState?> = staticCompositionLocalOf { null }

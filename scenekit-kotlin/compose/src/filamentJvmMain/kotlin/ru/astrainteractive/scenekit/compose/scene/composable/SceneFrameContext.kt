package ru.astrainteractive.scenekit.compose.scene.composable

import androidx.compose.runtime.Composable
import kotlinx.coroutines.flow.Flow
import ru.astrainteractive.scenekit.core.filament.SceneKitScene
import kotlin.coroutines.CoroutineContext

@Composable
internal expect fun rememberSceneFrameContext(scene: SceneKitScene): CoroutineContext

@Composable
internal expect fun rememberDisplayRefreshRates(): Flow<Float>

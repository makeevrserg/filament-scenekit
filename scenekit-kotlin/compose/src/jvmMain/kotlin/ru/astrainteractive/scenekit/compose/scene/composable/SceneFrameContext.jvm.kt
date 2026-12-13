package ru.astrainteractive.scenekit.compose.scene.composable

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.awt.LocalAwtWindow
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.emptyFlow
import ru.astrainteractive.scenekit.compose.scene.util.asDisplayRefreshRateFlow
import ru.astrainteractive.scenekit.core.filament.SceneKitScene
import java.awt.Window
import kotlin.coroutines.CoroutineContext
import kotlin.coroutines.EmptyCoroutineContext

@Composable
internal actual fun rememberSceneFrameContext(scene: SceneKitScene): CoroutineContext = EmptyCoroutineContext

@OptIn(ExperimentalComposeUiApi::class)
@Composable
internal actual fun rememberDisplayRefreshRates(): Flow<Float> {
    val window = LocalAwtWindow.current
    return remember(window) { window?.let(Window::asDisplayRefreshRateFlow) ?: emptyFlow() }
}

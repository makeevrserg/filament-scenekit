package ru.astrainteractive.scenekit.sample.compose.shared.scene.composable

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import ru.astrainteractive.scenekit.compose.scene.composable.SceneKitSceneComposable
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.composable.MeadowTouchComposable
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SceneState

private const val FRAME_ASPECT_RATIO = 1206f / 2622f
private const val FADE_IN_MILLIS = 400

@Composable
internal fun SceneStageComposable(
    sampleScene: SampleScene,
    state: SceneState,
    modifier: Modifier = Modifier
) {
    BoxWithConstraints(modifier = modifier) {
        val frameHeight = when (sampleScene) {
            SampleScene.WOOLGATHERING -> maxOf(maxHeight, maxWidth / FRAME_ASPECT_RATIO)
            SampleScene.CUSTOM -> maxHeight
        }
        SceneKitSceneComposable(
            scene = state.scene,
            modifier = Modifier.fillMaxSize(),
            frameHeight = frameHeight
        )
        AnimatedVisibility(
            visible = !state.isFrameShown,
            enter = fadeIn(),
            exit = fadeOut(animationSpec = tween(durationMillis = FADE_IN_MILLIS))
        ) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .background(MaterialTheme.colorScheme.background)
            )
        }
        state.scene?.let { scene ->
            when (sampleScene) {
                SampleScene.WOOLGATHERING -> {
                    MeadowTouchComposable(
                        scene = scene,
                        memory = state.meadowMemory,
                        frameHeight = frameHeight
                    )
                }
                SampleScene.CUSTOM -> Unit
            }
        }
    }
}

package com.flipperdevices.scenekit.compose.scene.composable

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import com.flipperdevices.scenekit.core.scene.SceneKitScene
import kotlinx.coroutines.flow.collectLatest

private const val PAUSED_FRAMES = 2

@Composable
public fun SceneKitSceneView(scene: SceneKitScene, modifier: Modifier = Modifier) {
    LaunchedEffect(scene) {
        scene.isPlaying.collectLatest { isPlaying ->
            if (isPlaying) {
                while (true) {
                    withFrameNanos(scene::advance)
                }
            } else {
                repeat(PAUSED_FRAMES) {
                    withFrameNanos(scene::advance)
                }
            }
        }
    }
    SceneSurface(scene, modifier)
}

@Composable
internal expect fun SceneSurface(scene: SceneKitScene, modifier: Modifier)

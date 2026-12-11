package com.flipperdevices.scenekit.compose.scene.composable

import android.view.SurfaceView
import android.view.TextureView
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.viewinterop.AndroidView
import com.flipperdevices.scenekit.core.model.RenderSettings
import com.flipperdevices.scenekit.core.scene.SceneKitScene
import com.flipperdevices.scenekit.core.scene.SceneViewBinding
import com.flipperdevices.scenekit.core.scene.attach
import kotlinx.coroutines.flow.MutableStateFlow

@Composable
internal actual fun SceneSurface(scene: SceneKitScene?, frameHeightPixels: Int, isVisible: Boolean, modifier: Modifier) {
    val renderSettings = remember(scene) { scene?.renderSettings ?: MutableStateFlow(RenderSettings.DEFAULT) }
    when (renderSettings.collectAsState().value.surfaceType) {
        RenderSettings.SurfaceType.TEXTURE_VIEW -> AndroidView(
            factory = ::TextureView,
            modifier = modifier,
            update = { view -> view.bindScene(scene, frameHeightPixels, isVisible) },
            onReset = { view -> view.bindScene(null, frameHeightPixels, isVisible) },
            onRelease = { view -> view.bindScene(null, frameHeightPixels, isVisible) },
        )

        RenderSettings.SurfaceType.SURFACE_VIEW -> AndroidView(
            factory = ::SurfaceView,
            modifier = modifier,
            update = { view -> view.bindScene(scene, frameHeightPixels, isVisible) },
            onReset = { view -> view.bindScene(null, frameHeightPixels, isVisible) },
            onRelease = { view -> view.bindScene(null, frameHeightPixels, isVisible) },
        )
    }
}

private fun TextureView.bindScene(scene: SceneKitScene?, frameHeightPixels: Int, isVisible: Boolean) {
    val binding = tag as? SceneViewBinding
    if (binding?.scene === scene) {
        binding?.updateFrameHeight(frameHeightPixels)
        binding?.updateVisibility(isVisible)
        return
    }
    binding?.detach()
    tag = scene?.attach(this, frameHeightPixels, isVisible)
}

private fun SurfaceView.bindScene(scene: SceneKitScene?, frameHeightPixels: Int, isVisible: Boolean) {
    val binding = tag as? SceneViewBinding
    if (binding?.scene === scene) {
        binding?.updateFrameHeight(frameHeightPixels)
        binding?.updateVisibility(isVisible)
        return
    }
    binding?.detach()
    tag = scene?.attach(this, frameHeightPixels, isVisible)
}

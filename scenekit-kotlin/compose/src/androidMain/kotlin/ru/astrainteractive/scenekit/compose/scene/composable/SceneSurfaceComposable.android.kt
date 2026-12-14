package ru.astrainteractive.scenekit.compose.scene.composable

import android.view.SurfaceView
import android.view.TextureView
import android.view.View
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.viewinterop.AndroidView
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import ru.astrainteractive.scenekit.core.filament.SceneKitScene
import ru.astrainteractive.scenekit.core.filament.SceneViewBinding
import ru.astrainteractive.scenekit.core.filament.attach
import ru.astrainteractive.scenekit.core.model.RenderSettings

private fun updateExistingBinding(
    view: View,
    scene: SceneKitScene?,
    frameHeightPixels: Int,
    isVisible: Boolean,
): Boolean {
    val binding = view.tag as? SceneViewBinding
    if (binding?.scene === scene) {
        binding?.updateFrameHeight(frameHeightPixels)
        binding?.updateVisibility(isVisible)
        return true
    }
    binding?.detach()
    return false
}

private fun bindTextureViewScene(
    view: TextureView,
    scene: SceneKitScene?,
    frameHeightPixels: Int,
    isVisible: Boolean,
) {
    val isReused = updateExistingBinding(
        view = view,
        scene = scene,
        frameHeightPixels = frameHeightPixels,
        isVisible = isVisible,
    )
    if (isReused) return
    view.tag = scene?.attach(
        view = view,
        frameHeight = frameHeightPixels,
        isVisible = isVisible,
    )
}

private fun bindSurfaceViewScene(
    view: SurfaceView,
    scene: SceneKitScene?,
    frameHeightPixels: Int,
    isVisible: Boolean,
) {
    val isReused = updateExistingBinding(
        view = view,
        scene = scene,
        frameHeightPixels = frameHeightPixels,
        isVisible = isVisible,
    )
    if (isReused) return
    view.tag = scene?.attach(
        view = view,
        frameHeight = frameHeightPixels,
        isVisible = isVisible,
    )
}

@Composable
private fun TextureViewSurfaceComposable(
    scene: SceneKitScene?,
    frameHeightPixels: Int,
    isVisible: Boolean,
    modifier: Modifier,
) {
    AndroidView(
        factory = ::TextureView,
        modifier = modifier,
        update = { view ->
            bindTextureViewScene(
                view = view,
                scene = scene,
                frameHeightPixels = frameHeightPixels,
                isVisible = isVisible,
            )
        },
        onReset = { view ->
            bindTextureViewScene(
                view = view,
                scene = null,
                frameHeightPixels = frameHeightPixels,
                isVisible = isVisible,
            )
        },
        onRelease = { view ->
            bindTextureViewScene(
                view = view,
                scene = null,
                frameHeightPixels = frameHeightPixels,
                isVisible = isVisible,
            )
        },
    )
}

@Composable
private fun SurfaceViewSurfaceComposable(
    scene: SceneKitScene?,
    frameHeightPixels: Int,
    isVisible: Boolean,
    modifier: Modifier,
) {
    AndroidView(
        factory = ::SurfaceView,
        modifier = modifier,
        update = { view ->
            bindSurfaceViewScene(
                view = view,
                scene = scene,
                frameHeightPixels = frameHeightPixels,
                isVisible = isVisible,
            )
        },
        onReset = { view ->
            bindSurfaceViewScene(
                view = view,
                scene = null,
                frameHeightPixels = frameHeightPixels,
                isVisible = isVisible,
            )
        },
        onRelease = { view ->
            bindSurfaceViewScene(
                view = view,
                scene = null,
                frameHeightPixels = frameHeightPixels,
                isVisible = isVisible,
            )
        },
    )
}

@Composable
internal actual fun SceneSurfaceComposable(
    scene: SceneKitScene?,
    frameHeightPixels: Int,
    isVisible: Boolean,
    modifier: Modifier,
) {
    val renderSettings = remember(scene) { scene?.renderSettings ?: MutableStateFlow(RenderSettings.DEFAULT) }
    val surfaceTypes = remember(renderSettings) {
        renderSettings
            .map { settings -> settings.surfaceType }
            .distinctUntilChanged()
    }
    when (surfaceTypes.collectAsState(initial = renderSettings.value.surfaceType).value) {
        RenderSettings.SurfaceType.TEXTURE_VIEW -> {
            TextureViewSurfaceComposable(
                scene = scene,
                frameHeightPixels = frameHeightPixels,
                isVisible = isVisible,
                modifier = modifier,
            )
        }
        RenderSettings.SurfaceType.SURFACE_VIEW -> {
            SurfaceViewSurfaceComposable(
                scene = scene,
                frameHeightPixels = frameHeightPixels,
                isVisible = isVisible,
                modifier = modifier,
            )
        }
    }
}

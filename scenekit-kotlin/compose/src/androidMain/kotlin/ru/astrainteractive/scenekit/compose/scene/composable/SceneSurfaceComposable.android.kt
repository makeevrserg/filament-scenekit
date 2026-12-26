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
    viewportCropWidth: Int,
    viewportCropHeight: Int,
    isVisible: Boolean,
): Boolean {
    val binding = view.tag as? SceneViewBinding
    if (binding?.scene === scene) {
        binding?.updateFrameHeight(frameHeightPixels)
        binding?.updateViewportCrop(viewportCropWidth, viewportCropHeight)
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
    viewportCropWidth: Int,
    viewportCropHeight: Int,
    isVisible: Boolean,
    onSceneAttached: ((SceneKitScene?) -> Unit)?,
) {
    val isReused = updateExistingBinding(
        view = view,
        scene = scene,
        frameHeightPixels = frameHeightPixels,
        viewportCropWidth = viewportCropWidth,
        viewportCropHeight = viewportCropHeight,
        isVisible = isVisible,
    )
    if (!isReused) {
        view.tag = scene?.attach(
            view = view,
            frameHeight = frameHeightPixels,
            isVisible = isVisible,
            viewportCropWidth = viewportCropWidth,
            viewportCropHeight = viewportCropHeight,
        )
    }
    onSceneAttached?.invoke(scene)
}

private fun bindSurfaceViewScene(
    view: SurfaceView,
    scene: SceneKitScene?,
    frameHeightPixels: Int,
    viewportCropWidth: Int,
    viewportCropHeight: Int,
    isVisible: Boolean,
    onSceneAttached: ((SceneKitScene?) -> Unit)?,
) {
    val isReused = updateExistingBinding(
        view = view,
        scene = scene,
        frameHeightPixels = frameHeightPixels,
        viewportCropWidth = viewportCropWidth,
        viewportCropHeight = viewportCropHeight,
        isVisible = isVisible,
    )
    if (!isReused) {
        view.tag = scene?.attach(
            view = view,
            frameHeight = frameHeightPixels,
            isVisible = isVisible,
            viewportCropWidth = viewportCropWidth,
            viewportCropHeight = viewportCropHeight,
        )
    }
    onSceneAttached?.invoke(scene)
}

@Composable
private fun TextureViewSurfaceComposable(
    scene: SceneKitScene?,
    frameHeightPixels: Int,
    viewportCropWidth: Int,
    viewportCropHeight: Int,
    isVisible: Boolean,
    modifier: Modifier,
    onSceneAttached: ((SceneKitScene?) -> Unit)?,
) {
    AndroidView(
        factory = ::TextureView,
        modifier = modifier,
        update = { view ->
            bindTextureViewScene(
                view = view,
                scene = scene,
                frameHeightPixels = frameHeightPixels,
                viewportCropWidth = viewportCropWidth,
                viewportCropHeight = viewportCropHeight,
                isVisible = isVisible,
                onSceneAttached = onSceneAttached,
            )
        },
        onReset = { view ->
            bindTextureViewScene(
                view = view,
                scene = null,
                frameHeightPixels = frameHeightPixels,
                viewportCropWidth = 0,
                viewportCropHeight = 0,
                isVisible = isVisible,
                onSceneAttached = onSceneAttached,
            )
        },
        onRelease = { view ->
            bindTextureViewScene(
                view = view,
                scene = null,
                frameHeightPixels = frameHeightPixels,
                viewportCropWidth = 0,
                viewportCropHeight = 0,
                isVisible = isVisible,
                onSceneAttached = onSceneAttached,
            )
        },
    )
}

@Composable
private fun SurfaceViewSurfaceComposable(
    scene: SceneKitScene?,
    frameHeightPixels: Int,
    viewportCropWidth: Int,
    viewportCropHeight: Int,
    isVisible: Boolean,
    modifier: Modifier,
    onSceneAttached: ((SceneKitScene?) -> Unit)?,
) {
    AndroidView(
        factory = ::SurfaceView,
        modifier = modifier,
        update = { view ->
            bindSurfaceViewScene(
                view = view,
                scene = scene,
                frameHeightPixels = frameHeightPixels,
                viewportCropWidth = viewportCropWidth,
                viewportCropHeight = viewportCropHeight,
                isVisible = isVisible,
                onSceneAttached = onSceneAttached,
            )
        },
        onReset = { view ->
            bindSurfaceViewScene(
                view = view,
                scene = null,
                frameHeightPixels = frameHeightPixels,
                viewportCropWidth = 0,
                viewportCropHeight = 0,
                isVisible = isVisible,
                onSceneAttached = onSceneAttached,
            )
        },
        onRelease = { view ->
            bindSurfaceViewScene(
                view = view,
                scene = null,
                frameHeightPixels = frameHeightPixels,
                viewportCropWidth = 0,
                viewportCropHeight = 0,
                isVisible = isVisible,
                onSceneAttached = onSceneAttached,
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
    viewportCropWidth: Int,
    viewportCropHeight: Int,
    onSceneAttached: ((SceneKitScene?) -> Unit)?,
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
                viewportCropWidth = viewportCropWidth,
                viewportCropHeight = viewportCropHeight,
                isVisible = isVisible,
                modifier = modifier,
                onSceneAttached = onSceneAttached,
            )
        }
        RenderSettings.SurfaceType.SURFACE_VIEW -> {
            SurfaceViewSurfaceComposable(
                scene = scene,
                frameHeightPixels = frameHeightPixels,
                viewportCropWidth = viewportCropWidth,
                viewportCropHeight = viewportCropHeight,
                isVisible = isVisible,
                modifier = modifier,
                onSceneAttached = onSceneAttached,
            )
        }
    }
}

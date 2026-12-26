package ru.astrainteractive.scenekit.compose.scene.composable

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Spacer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asComposeImageBitmap
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import org.jetbrains.skia.Bitmap
import org.jetbrains.skia.ColorAlphaType
import org.jetbrains.skia.ColorType
import org.jetbrains.skia.ImageInfo
import ru.astrainteractive.scenekit.core.filament.SceneKitScene
import ru.astrainteractive.scenekit.core.filament.frames
import ru.astrainteractive.scenekit.core.filament.resize
import kotlin.math.roundToInt

private const val BYTES_PER_PIXEL = 4

@Composable
private fun SceneCanvasComposable(
    scene: SceneKitScene,
    frameHeightPixels: Int,
    isVisible: Boolean,
    modifier: Modifier,
) {
    val settings by scene.renderSettings.collectAsState()
    val frame by scene.frames.collectAsState()
    var size by remember(scene) { mutableStateOf(IntSize.Zero) }
    val bitmap = remember(scene) { Bitmap() }
    DisposableEffect(bitmap) {
        onDispose { bitmap.close() }
    }
    DisposableEffect(
        scene,
        isVisible,
    ) {
        scene.setVisible(isVisible)
        onDispose { scene.setVisible(true) }
    }
    LaunchedEffect(
        scene,
        size,
        frameHeightPixels,
        settings.renderScale,
    ) {
        scene.resize(
            width = size.width.times(settings.renderScale).roundToInt(),
            height = size.height.times(settings.renderScale).roundToInt(),
            frameHeight = frameHeightPixels.times(settings.renderScale).roundToInt(),
        )
    }
    Canvas(modifier.onSizeChanged { changed -> size = changed }) {
        val shown = frame ?: return@Canvas
        val info = ImageInfo(
            width = shown.width,
            height = shown.height,
            colorType = ColorType.RGBA_8888,
            alphaType = ColorAlphaType.PREMUL,
        )
        bitmap.installPixels(
            info,
            shown.rgba,
            shown.width * BYTES_PER_PIXEL,
        )
        drawImage(
            image = bitmap.asComposeImageBitmap(),
            srcSize = IntSize(shown.width, shown.height),
            dstOffset = IntOffset.Zero,
            dstSize = IntSize(this.size.width.roundToInt(), this.size.height.roundToInt()),
        )
    }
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
    SideEffect {
        onSceneAttached?.invoke(scene)
    }
    if (scene == null) {
        Spacer(modifier)
    } else {
        SceneCanvasComposable(
            scene = scene,
            frameHeightPixels = frameHeightPixels,
            isVisible = isVisible,
            modifier = modifier,
        )
    }
}

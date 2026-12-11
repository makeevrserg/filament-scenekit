package com.flipperdevices.scenekit.compose.scene.composable

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Spacer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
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
import com.flipperdevices.scenekit.core.scene.SceneKitScene
import com.flipperdevices.scenekit.core.scene.frames
import com.flipperdevices.scenekit.core.scene.resize
import org.jetbrains.skia.Bitmap
import org.jetbrains.skia.ColorAlphaType
import org.jetbrains.skia.ColorType
import org.jetbrains.skia.ImageInfo
import kotlin.math.roundToInt

private const val BYTES_PER_PIXEL = 4

@Composable
internal actual fun SceneSurface(scene: SceneKitScene?, frameHeightPixels: Int, isVisible: Boolean, modifier: Modifier) {
    if (scene == null) {
        Spacer(modifier)
    } else {
        SceneCanvas(scene, frameHeightPixels, isVisible, modifier)
    }
}

@Composable
private fun SceneCanvas(scene: SceneKitScene, frameHeightPixels: Int, isVisible: Boolean, modifier: Modifier) {
    val settings by scene.renderSettings.collectAsState()
    val frame by scene.frames.collectAsState()
    var size by remember(scene) { mutableStateOf(IntSize.Zero) }
    val bitmap = remember(scene) { Bitmap() }
    DisposableEffect(bitmap) {
        onDispose { bitmap.close() }
    }
    DisposableEffect(scene, isVisible) {
        scene.setVisible(isVisible)
        onDispose { scene.setVisible(true) }
    }
    LaunchedEffect(scene, size, frameHeightPixels, settings.renderScale) {
        scene.resize(
            width = (size.width * settings.renderScale).roundToInt(),
            height = (size.height * settings.renderScale).roundToInt(),
            frameHeight = (frameHeightPixels * settings.renderScale).roundToInt(),
        )
    }
    Canvas(modifier.onSizeChanged { changed -> size = changed }) {
        val shown = frame ?: return@Canvas
        val info = ImageInfo(shown.width, shown.height, ColorType.RGBA_8888, ColorAlphaType.PREMUL)
        bitmap.installPixels(info, shown.rgba, shown.width * BYTES_PER_PIXEL)
        drawImage(
            image = bitmap.asComposeImageBitmap(),
            srcSize = IntSize(shown.width, shown.height),
            dstOffset = IntOffset.Zero,
            dstSize = IntSize(this.size.width.roundToInt(), this.size.height.roundToInt()),
        )
    }
}

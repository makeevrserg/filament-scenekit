package ru.astrainteractive.scenekit.compose.scene.util

import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.toComposeImageBitmap
import org.jetbrains.skia.ColorAlphaType
import org.jetbrains.skia.ColorType
import org.jetbrains.skia.Image
import org.jetbrains.skia.ImageInfo
import ru.astrainteractive.scenekit.core.model.SceneCapture

private const val BYTES_PER_PIXEL = 4

public actual fun SceneCapture.toImageBitmap(): ImageBitmap {
    val info = ImageInfo(
        width = width,
        height = height,
        colorType = ColorType.RGBA_8888,
        alphaType = ColorAlphaType.OPAQUE,
    )
    return Image
        .makeRaster(
            imageInfo = info,
            bytes = rgba,
            rowBytes = width * BYTES_PER_PIXEL,
        )
        .toComposeImageBitmap()
}

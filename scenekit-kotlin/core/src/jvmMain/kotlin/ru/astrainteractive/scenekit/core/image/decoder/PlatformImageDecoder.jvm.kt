package ru.astrainteractive.scenekit.core.image.decoder

import ru.astrainteractive.scenekit.core.image.api.ImageDecoder
import ru.astrainteractive.scenekit.core.image.model.RgbaImage
import java.io.ByteArrayInputStream
import javax.imageio.ImageIO

internal actual class PlatformImageDecoder actual constructor() : ImageDecoder {
    actual override fun decode(bytes: ByteArray): RgbaImage? {
        val image = ImageIO.read(ByteArrayInputStream(bytes)) ?: return null
        val width = image.width
        val height = image.height
        val argb = image.getRGB(
            0,
            0,
            width,
            height,
            null,
            0,
            width,
        )
        val rgba = ByteArray(width * height * BYTES_PER_PIXEL)
        argb.forEachIndexed { index, pixel ->
            val offset = index * BYTES_PER_PIXEL
            rgba[offset] = pixel.shr(RED_SHIFT).toByte()
            rgba[offset + 1] = pixel.shr(GREEN_SHIFT).toByte()
            rgba[offset + 2] = pixel.toByte()
            rgba[offset + 3] = pixel.ushr(ALPHA_SHIFT).toByte()
        }
        return RgbaImage(
            width = width,
            height = height,
            pixels = rgba,
        )
    }

    private companion object {
        const val BYTES_PER_PIXEL = 4
        const val RED_SHIFT = 16
        const val GREEN_SHIFT = 8
        const val ALPHA_SHIFT = 24
    }
}

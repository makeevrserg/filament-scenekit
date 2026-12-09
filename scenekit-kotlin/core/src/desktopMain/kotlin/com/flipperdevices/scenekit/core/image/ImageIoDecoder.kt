package com.flipperdevices.scenekit.core.image

import com.flipperdevices.scenekit.core.api.ImageDecoder
import com.flipperdevices.scenekit.core.model.RgbaImage
import java.io.ByteArrayInputStream
import javax.imageio.ImageIO


internal object ImageIoDecoder : ImageDecoder {
    override fun decode(bytes: ByteArray): RgbaImage? {
        val image = ImageIO.read(ByteArrayInputStream(bytes)) ?: return null
        val width = image.width
        val height = image.height
        val argb = image.getRGB(0, 0, width, height, null, 0, width)
        val rgba = ByteArray(width * height * BYTES_PER_PIXEL)
        argb.forEachIndexed { index, pixel ->
            val offset = index * BYTES_PER_PIXEL
            rgba[offset] = (pixel shr RED_SHIFT).toByte()
            rgba[offset + 1] = (pixel shr GREEN_SHIFT).toByte()
            rgba[offset + 2] = pixel.toByte()
            rgba[offset + 3] = (pixel ushr ALPHA_SHIFT).toByte()
        }
        return RgbaImage(width, height, rgba)
    }

    private const val BYTES_PER_PIXEL = 4
    private const val RED_SHIFT = 16
    private const val GREEN_SHIFT = 8
    private const val ALPHA_SHIFT = 24
}

package ru.astrainteractive.scenekit.core.image.decoder

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import ru.astrainteractive.scenekit.core.image.api.ImageDecoder
import ru.astrainteractive.scenekit.core.image.model.RgbaImage
import java.nio.ByteBuffer

internal actual class PlatformImageDecoder actual constructor() : ImageDecoder {
    actual override fun decode(bytes: ByteArray): RgbaImage? {
        val options = BitmapFactory.Options()
        options.inPremultiplied = false
        options.inPreferredConfig = Bitmap.Config.ARGB_8888
        options.inScaled = false
        val bitmap = BitmapFactory.decodeByteArray(
            bytes,
            0,
            bytes.size,
            options,
        ) ?: return null
        val pixels = ByteBuffer.allocate(bitmap.byteCount)
        bitmap.copyPixelsToBuffer(pixels)
        val image = RgbaImage(
            width = bitmap.width,
            height = bitmap.height,
            pixels = pixels.array(),
        )
        bitmap.recycle()
        return image
    }
}

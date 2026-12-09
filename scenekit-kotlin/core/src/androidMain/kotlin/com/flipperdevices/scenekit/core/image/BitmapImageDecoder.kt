package com.flipperdevices.scenekit.core.image

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import com.flipperdevices.scenekit.core.api.ImageDecoder
import com.flipperdevices.scenekit.core.model.RgbaImage
import java.nio.ByteBuffer


internal object BitmapImageDecoder : ImageDecoder {
    override fun decode(bytes: ByteArray): RgbaImage? {
        val options = BitmapFactory.Options().apply {
            inPremultiplied = false
            inPreferredConfig = Bitmap.Config.ARGB_8888
            inScaled = false
        }
        val bitmap = BitmapFactory.decodeByteArray(bytes, 0, bytes.size, options) ?: return null
        val pixels = ByteBuffer.allocate(bitmap.byteCount)
        bitmap.copyPixelsToBuffer(pixels)
        val image = RgbaImage(bitmap.width, bitmap.height, pixels.array())
        bitmap.recycle()
        return image
    }
}

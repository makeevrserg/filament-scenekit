package com.flipperdevices.scenekit.compose.scene.image

import android.graphics.Bitmap
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import com.flipperdevices.scenekit.core.model.SceneCapture
import java.nio.ByteBuffer

public actual fun SceneCapture.toImageBitmap(): ImageBitmap {
    val bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
    bitmap.copyPixelsFromBuffer(ByteBuffer.wrap(rgba))
    bitmap.setHasAlpha(false)
    return bitmap.asImageBitmap()
}

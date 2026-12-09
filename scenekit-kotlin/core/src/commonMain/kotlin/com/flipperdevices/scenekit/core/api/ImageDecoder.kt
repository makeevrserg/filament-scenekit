package com.flipperdevices.scenekit.core.api

import com.flipperdevices.scenekit.core.model.RgbaImage

internal fun interface ImageDecoder {
    fun decode(bytes: ByteArray): RgbaImage?
}

package ru.astrainteractive.scenekit.core.image.api

import ru.astrainteractive.scenekit.core.image.model.RgbaImage

internal fun interface ImageDecoder {
    fun decode(bytes: ByteArray): RgbaImage?
}

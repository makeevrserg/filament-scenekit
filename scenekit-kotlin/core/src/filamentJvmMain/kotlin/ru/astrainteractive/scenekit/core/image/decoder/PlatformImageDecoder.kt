package ru.astrainteractive.scenekit.core.image.decoder

import ru.astrainteractive.scenekit.core.image.api.ImageDecoder
import ru.astrainteractive.scenekit.core.image.model.RgbaImage

internal expect class PlatformImageDecoder() : ImageDecoder {
    override fun decode(bytes: ByteArray): RgbaImage?
}

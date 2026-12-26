package ru.astrainteractive.scenekit.tools.firstframe.util

import ru.astrainteractive.scenekit.tools.firstframe.model.FirstFrameArgumentError
import ru.astrainteractive.scenekit.tools.firstframe.model.ImageSize

internal fun parseImageSize(raw: String): Result<ImageSize> {
    val sides = raw.split('x').map(String::toIntOrNull)
    val width = sides.first()
    val height = sides.last()
    if (sides.size != 2 || width == null || height == null) {
        return Result.failure(FirstFrameArgumentError("Size '$raw' is not <width>x<height>, for example 1206x2622"))
    }
    val sideRange = 1..ImageSize.MAX_SIDE
    if (width !in sideRange || height !in sideRange) {
        return Result.failure(FirstFrameArgumentError("Each side of size '$raw' must be 1 to ${ImageSize.MAX_SIDE}"))
    }
    return Result.success(ImageSize(width = width, height = height))
}

package ru.astrainteractive.scenekit.tools.firstframe.util

import okio.Path
import ru.astrainteractive.scenekit.tools.firstframe.model.FirstFrameArgumentError
import ru.astrainteractive.scenekit.tools.firstframe.model.ImageFormat

internal fun parseImageFormat(imagePath: Path): Result<ImageFormat> {
    return when (imagePath.name.substringAfterLast('.', "").lowercase()) {
        "png" -> Result.success(ImageFormat.PNG)
        "jpg", "jpeg" -> Result.success(ImageFormat.JPEG)
        else -> Result.failure(FirstFrameArgumentError("Output '$imagePath' must end in .png, .jpg or .jpeg"))
    }
}

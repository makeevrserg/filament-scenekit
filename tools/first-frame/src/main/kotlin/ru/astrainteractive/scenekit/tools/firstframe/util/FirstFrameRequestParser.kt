package ru.astrainteractive.scenekit.tools.firstframe.util

import okio.Path.Companion.toPath
import ru.astrainteractive.scenekit.tools.firstframe.model.FirstFrameArgumentError
import ru.astrainteractive.scenekit.tools.firstframe.model.FirstFrameRequest
import ru.astrainteractive.scenekit.tools.firstframe.model.ImageSize

private const val SIZE_OPTION = "--size"
private const val BINDING_OPTION = "--binding"

internal fun parseFirstFrameRequest(arguments: List<String>): Result<FirstFrameRequest> {
    val paths = mutableListOf<String>()
    val rawSizes = mutableListOf<String>()
    val rawBindings = mutableMapOf<String, String>()
    val remaining = arguments.iterator()
    while (remaining.hasNext()) {
        val argument = remaining.next()
        if (!argument.startsWith("--")) {
            paths += argument
            continue
        }
        if (argument != SIZE_OPTION && argument != BINDING_OPTION) {
            return Result.failure(FirstFrameArgumentError("Unknown option '$argument'"))
        }
        if (!remaining.hasNext()) {
            return Result.failure(FirstFrameArgumentError("Option '$argument' needs a value"))
        }
        val value = remaining.next()
        if (argument == SIZE_OPTION) {
            rawSizes += value
            continue
        }
        val bindingName = value.substringBefore('=', "")
        if (bindingName.isEmpty()) {
            return Result.failure(FirstFrameArgumentError("Binding '$value' is not <name>=<value>"))
        }
        rawBindings[bindingName] = value.substringAfter('=')
    }
    if (paths.size != 2) {
        val message = "Expected a scene file and an output image, got ${paths.size} path(s)"
        return Result.failure(FirstFrameArgumentError(message))
    }
    val imagePath = paths.last().toPath()
    val imageFormat = parseImageFormat(imagePath).getOrElse { t -> return Result.failure(t) }
    val imageSize = rawSizes.lastOrNull()
        .let { rawSize -> if (rawSize == null) Result.success(ImageSize.DEFAULT) else parseImageSize(rawSize) }
        .getOrElse { t -> return Result.failure(t) }
    val request = FirstFrameRequest(
        scenePath = paths.first().toPath(),
        imagePath = imagePath,
        imageFormat = imageFormat,
        imageSize = imageSize,
        rawBindings = rawBindings
    )
    return Result.success(request)
}

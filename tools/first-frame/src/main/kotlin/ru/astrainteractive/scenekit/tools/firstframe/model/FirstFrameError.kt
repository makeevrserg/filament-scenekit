package ru.astrainteractive.scenekit.tools.firstframe.model

internal sealed class FirstFrameError(message: String, cause: Throwable?) : Exception(message, cause)

internal class FirstFrameArgumentError(message: String) : FirstFrameError(message, null)

internal class FirstFrameBindingError(message: String) : FirstFrameError(message, null)

internal class FirstFrameLoadError(message: String, cause: Throwable) : FirstFrameError(message, cause)

internal class FirstFrameRenderError(message: String, cause: Throwable?) : FirstFrameError(message, cause)

internal class FirstFrameImageError(message: String, cause: Throwable) : FirstFrameError(message, cause)

internal class FirstFrameUnknownError(message: String, cause: Throwable) : FirstFrameError(message, cause)

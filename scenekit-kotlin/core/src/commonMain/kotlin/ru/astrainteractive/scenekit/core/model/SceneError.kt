package ru.astrainteractive.scenekit.core.model

public sealed class SceneError(
    message: String,
    cause: Throwable?,
) : Exception(message, cause)

public class SceneLoadError(
    message: String,
    cause: Throwable?,
) : SceneError(message, cause)

public class SceneCommandError(
    message: String,
    cause: Throwable?,
) : SceneError(message, cause)

public class SceneCaptureError(
    message: String,
    cause: Throwable?,
) : SceneError(message, cause)

public class SceneEnvironmentError(
    message: String,
    cause: Throwable?,
) : SceneError(message, cause)

public class SceneRenderError(
    message: String,
    cause: Throwable?,
) : SceneError(message, cause)

public class SceneParseError(
    message: String,
    cause: Throwable?,
) : SceneError(message, cause)

public class SceneUnknownError(
    message: String,
    cause: Throwable?,
) : SceneError(message, cause)

package ru.astrainteractive.scenekit.tools.firstframe.model

internal sealed interface ExportFirstFrameResult {
    data object Exported : ExportFirstFrameResult

    data class InvalidBindings(val t: Throwable) : ExportFirstFrameResult

    data class Failed(val t: Throwable) : ExportFirstFrameResult
}

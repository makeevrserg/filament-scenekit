package ru.astrainteractive.scenekit.core.pacing.model

internal enum class LoadStage(val label: String) {
    MANIFEST_READ("manifestRead"),
    RUST_LOAD("rustLoad"),
    DESCRIPTION("description"),
    FIRST_FRAME("firstFrame"),
    LOOK("look"),
    MATERIALS("materials"),
    IMAGE_ARRAYS("imageArrays"),
    GEOMETRY("geometry"),
    NODES("nodes"),
    FIRST_APPLY("firstApply"),
    FINISH("finish"),
}

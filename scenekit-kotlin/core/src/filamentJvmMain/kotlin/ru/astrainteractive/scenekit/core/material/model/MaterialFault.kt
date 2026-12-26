package ru.astrainteractive.scenekit.core.material.model

internal enum class MaterialFault(val reason: String) {
    DAMAGED("is damaged"),
    OTHER_VERSION("was compiled by the matc of another Filament release"),
    BACKEND_MISSING("has no shaders for the graphics backend of this system"),
}

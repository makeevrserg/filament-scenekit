package ru.astrainteractive.scenekit.core.filament

import sceneapi.v1.SceneDescription
import uniffi.sk_ffi.SkCore

internal class LoadedCore(
    val core: SkCore,
    val isPacked: Boolean,
    val description: SceneDescription,
)

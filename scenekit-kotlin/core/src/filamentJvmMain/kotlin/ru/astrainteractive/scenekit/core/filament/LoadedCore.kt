package ru.astrainteractive.scenekit.core.filament

import okio.ByteString
import sceneapi.v1.SceneDescription
import uniffi.sk_ffi.SkCore
import java.nio.ByteBuffer

internal class PreloadedCubemap(
    val hash: ByteString,
    val buffer: ByteBuffer,
)

internal class LoadedCore(
    val core: SkCore,
    val isPacked: Boolean,
    val description: SceneDescription,
    val preloadedEnvironment: Map<String, PreloadedCubemap>,
    val preloadedMaterials: Map<String, MaterialState?>,
)

package ru.astrainteractive.scenekit.core.filament

import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.model.SceneLoadError
import ru.astrainteractive.scenekit.core.util.toSceneLoadError
import sceneapi.v1.SceneDescription
import uniffi.sk_ffi.SkCore

private const val PACKED_MANIFEST = "packed/manifest.json"
private const val SOURCE_MANIFEST = "manifest.json"

internal fun loadSceneCore(folder: SceneFolder): Result<LoadedCore> {
    val packed = runCatching { folder.readOrNull(PACKED_MANIFEST) { readByteArray() } }
        .getOrElse { t -> return Result.failure(t.toSceneLoadError(folder.name)) }
    val source = if (packed != null) {
        null
    } else {
        runCatching { folder.readOrNull(SOURCE_MANIFEST) { readByteArray() } }
            .getOrElse { t -> return Result.failure(t.toSceneLoadError(folder.name)) }
    }
    val manifest = packed ?: source
    if (manifest == null) {
        val message = "no $SOURCE_MANIFEST or $PACKED_MANIFEST in ${folder.name}"
        return Result.failure(SceneLoadError(message, null))
    }
    val core = runCatching { SkCore.loadBytes(manifestJson = manifest, moduleColors = false) }
        .getOrElse { t -> return Result.failure(t.toSceneLoadError(folder.name)) }
    val description = runCatching { SceneDescription.ADAPTER.decode(core.description()) }
        .getOrElse { t ->
            core.close()
            return Result.failure(t.toSceneLoadError(folder.name))
        }
    return Result.success(
        LoadedCore(
            core = core,
            isPacked = packed != null,
            description = description,
        ),
    )
}

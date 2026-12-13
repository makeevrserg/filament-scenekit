package ru.astrainteractive.scenekit.core.filament

import kotlinx.coroutines.Job
import kotlinx.coroutines.ensureActive
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.pacing.memory.LoadTiming
import ru.astrainteractive.scenekit.core.pacing.model.LoadStage
import uniffi.sk_ffi.SkCore

private const val PACKED_MANIFEST = "packed/manifest.json"
private const val SOURCE_MANIFEST = "manifest.json"

internal fun loadSceneCore(
    folder: SceneFolder,
    loadJob: Job,
    timing: LoadTiming,
): LoadedCore {
    loadJob.ensureActive()
    timing.sceneName = folder.name
    val packed = timing.measure(LoadStage.MANIFEST_READ) { folder.readOrNull(PACKED_MANIFEST) { readByteArray() } }
    val manifest = packed ?: timing.measure(LoadStage.MANIFEST_READ) { folder.readBytes(SOURCE_MANIFEST) }
    val loaded = timing.measure(LoadStage.RUST_LOAD) { SkCore.loadBytes(manifest, false) }
    return LoadedCore(core = loaded, isPacked = packed != null)
}

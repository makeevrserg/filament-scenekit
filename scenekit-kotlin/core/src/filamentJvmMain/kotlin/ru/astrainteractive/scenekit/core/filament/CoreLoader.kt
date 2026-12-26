package ru.astrainteractive.scenekit.core.filament

import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Job
import kotlinx.coroutines.async
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.withContext
import okio.ByteString.Companion.toByteString
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.manifest.model.MotionMode
import ru.astrainteractive.scenekit.core.manifest.model.RenderOptions
import ru.astrainteractive.scenekit.core.manifest.util.isIndirectLightDisabled
import ru.astrainteractive.scenekit.core.manifest.util.motionMode
import ru.astrainteractive.scenekit.core.manifest.util.skippedMaterials
import ru.astrainteractive.scenekit.core.pacing.memory.LoadTiming
import ru.astrainteractive.scenekit.core.pacing.model.LoadStage
import ru.astrainteractive.scenekit.core.util.parseMaterialParams
import ru.astrainteractive.scenekit.core.util.toDirectByteBuffer
import sceneapi.v1.DatablockDesc
import sceneapi.v1.PrimitiveDesc
import sceneapi.v1.SceneDescription
import uniffi.sk_ffi.SkCore

private const val PACKED_MANIFEST = "packed/manifest.json"
private const val PACKED_TIMELINES = "packed/timelines.skanim"
private const val SOURCE_MANIFEST = "manifest.json"
private const val PACKED_PARAMS_ROOT = "packed/materials"
private const val PARAMS_ROOT = "materials"
private const val MOTION_SHADER = "motion"
private const val MOTION_PASS_SHADER = "motionPass"
private const val INSTANCED_SHADER = "instanced"
private const val LOG_TAG = "SceneKitCoreLoader"

private class PreloadedCoreAssets(
    val materials: Map<String, MaterialState?>,
    val environment: Map<String, PreloadedCubemap>,
    val curlBlobs: List<ByteArray>,
)

internal fun interface SceneCoreLoader {
    suspend operator fun invoke(
        folder: SceneFolder,
        loadJob: Job,
        timing: LoadTiming,
    ): LoadedCore
}

private fun collectBlockMaterialIds(block: DatablockDesc, skipped: Set<String>): List<String> {
    val procedural = block.procedural
    val ids = if (procedural != null) {
        listOfNotNull(procedural.material)
    } else {
        block.primitives?.primitives.orEmpty().mapNotNull(PrimitiveDesc::material)
    }
    return ids.filter { id -> id !in skipped }
}

private fun collectAllMaterialIds(description: SceneDescription, skipped: Set<String>): Set<String> {
    val ids = LinkedHashSet<String>()
    description.datablocks.forEach { block -> ids.addAll(collectBlockMaterialIds(block, skipped)) }
    description.lsystems.forEach { recipe ->
        recipe.trunk_material?.takeIf { id -> id !in skipped }?.let(ids::add)
        recipe.pen_materials.filter { id -> id !in skipped }.forEach(ids::add)
    }
    return ids
}

private fun preloadEnvironment(
    folder: SceneFolder,
    description: SceneDescription,
    options: RenderOptions,
): Map<String, PreloadedCubemap> {
    val environment = description.environment ?: return emptyMap()
    val preloaded = LinkedHashMap<String, PreloadedCubemap>()
    fun loadKtx(path: String) {
        if (path in preloaded) return
        val bytes = folder.readOrNull(path) { readByteArray() } ?: return
        preloaded[path] = PreloadedCubemap(
            hash = bytes.toByteString().sha256(),
            buffer = bytes.toDirectByteBuffer(),
        )
    }
    environment.ibl.forEach { ibl ->
        if (ibl.lights && !options.isIndirectLightDisabled) loadKtx("assets/ibl/${ibl.uid}_ibl.ktx")
        if (ibl.visible) loadKtx("assets/ibl/${ibl.uid}_skybox.ktx")
    }
    return preloaded
}

private fun preloadMaterialStates(
    folder: SceneFolder,
    paramsRoot: String,
    materialIds: Set<String>,
    logger: SceneLogger,
): Map<String, MaterialState?> {
    val preloaded = HashMap<String, MaterialState?>(materialIds.size)
    materialIds.forEach { id ->
        val path = "$paramsRoot/$id.params.json"
        val text = folder.readOrNull(path) { readUtf8() }
        preloaded[id] = if (text == null) {
            logger.warn(LOG_TAG, "material params missing: $path")
            null
        } else {
            parseMaterialParams(id, text).fold(
                onSuccess = ::MaterialState,
                onFailure = { t ->
                    logger.warn(LOG_TAG, "material params invalid: $path", t)
                    null
                },
            )
        }
    }
    return preloaded
}

private fun preloadCurlBlobs(
    folder: SceneFolder,
    uris: List<String>,
    logger: SceneLogger,
): List<ByteArray> {
    if (uris.isEmpty()) return emptyList()
    return uris.mapNotNull { uri ->
        val bytes = folder.readOrNull(uri) { readByteArray() }
        if (bytes == null) logger.warn(LOG_TAG, "baked curl file missing: $uri")
        bytes
    }
}

internal suspend fun loadSceneCore(
    folder: SceneFolder,
    loadJob: Job,
    timing: LoadTiming,
    loadDispatcher: CoroutineDispatcher,
    options: RenderOptions,
    logger: SceneLogger,
): LoadedCore = withContext(loadDispatcher) {
    loadJob.ensureActive()
    val packed = timing.measure(LoadStage.MANIFEST_READ) { folder.readOrNull(PACKED_MANIFEST) { readByteArray() } }
    val manifest = packed ?: timing.measure(LoadStage.MANIFEST_READ) { folder.readBytes(SOURCE_MANIFEST) }
    val timelines = if (packed != null) {
        timing.measure(LoadStage.MANIFEST_READ) {
            folder.readOrNull(PACKED_TIMELINES) { readByteArray() }
        } ?: ByteArray(0)
    } else {
        ByteArray(0)
    }
    loadJob.ensureActive()
    val loaded = timing.measure(LoadStage.RUST_LOAD) {
        SkCore.loadPrepared(
            manifestJson = manifest,
            timelinesBlob = timelines,
            curlBlobs = emptyList(),
            moduleColors = false,
        )
    }
    try {
        loadJob.ensureActive()
        val description = timing.measure(LoadStage.DESCRIPTION) {
            SceneDescription.ADAPTER.decode(loaded.description())
        }
        loadJob.ensureActive()
        val isPacked = packed != null
        val paramsRoot = if (isPacked) PACKED_PARAMS_ROOT else PARAMS_ROOT
        val skipped = options.skippedMaterials
        val materialIds = collectAllMaterialIds(description, skipped)
        val preloaded = coroutineScope {
            val materialsDeferred = async {
                preloadMaterialStates(
                    folder = folder,
                    paramsRoot = paramsRoot,
                    materialIds = materialIds,
                    logger = logger,
                )
            }
            val environmentDeferred = async {
                preloadEnvironment(
                    folder = folder,
                    description = description,
                    options = options,
                )
            }
            val curlsDeferred = async {
                preloadCurlBlobs(
                    folder = folder,
                    uris = description.baked_curl_path_uris,
                    logger = logger,
                )
            }
            PreloadedCoreAssets(
                materials = materialsDeferred.await(),
                environment = environmentDeferred.await(),
                curlBlobs = curlsDeferred.await(),
            )
        }
        loadJob.ensureActive()
        val requiredShaders = when (options.motionMode) {
            MotionMode.CPU -> null
            MotionMode.PASS -> listOf(MOTION_PASS_SHADER, INSTANCED_SHADER)
            MotionMode.VERTEX -> listOf(MOTION_SHADER)
        }
        val motionDatablocks = description.datablocks.indices.filter { index ->
            val ids = collectBlockMaterialIds(description.datablocks[index], skipped)
            requiredShaders != null && ids.isNotEmpty() && ids.all { id ->
                val shaders = preloaded.materials[id]?.params?.shaders.orEmpty()
                requiredShaders.all(shaders::containsKey)
            }
        }
        timing.measure(LoadStage.RUST_LOAD) {
            loaded.start(
                motionDatablocks = motionDatablocks.map(Int::toUInt),
                curlBlobs = preloaded.curlBlobs,
            )
        }
        LoadedCore(
            core = loaded,
            isPacked = isPacked,
            description = description,
            preloadedEnvironment = preloaded.environment,
            preloadedMaterials = preloaded.materials,
        )
    } catch (t: Throwable) {
        loaded.close()
        throw t
    }
}

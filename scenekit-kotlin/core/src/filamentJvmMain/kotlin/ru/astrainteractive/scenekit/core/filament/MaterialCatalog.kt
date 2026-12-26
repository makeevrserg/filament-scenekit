package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Material
import com.google.android.filament.Material.CompilerPriorityQueue
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.yield
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.folder.okio.readDirectOrNull
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.material.model.MaterialParams
import ru.astrainteractive.scenekit.core.material.model.MeshKind
import ru.astrainteractive.scenekit.core.material.model.SamplerSpec
import ru.astrainteractive.scenekit.core.model.SceneLoadError
import ru.astrainteractive.scenekit.core.util.findMaterialFault
import ru.astrainteractive.scenekit.core.util.parseMaterialParams
import java.nio.ByteBuffer

internal class MaterialWarmRequest(
    val id: String,
    val kind: MeshKind,
)

private class PendingShaderLoad(
    val file: String,
    val key: String,
    val kind: MeshKind,
    val payload: ByteBuffer?,
)

internal class MaterialCatalog(
    private val sceneEngine: SceneEngine,
    private val folder: SceneFolder,
    private val paramsRoot: String,
    preloadedStates: Map<String, MaterialState?>,
    val textureStore: MaterialTextureStore,
    val compileTracker: MaterialCompileTracker,
    private val logger: SceneLogger,
) {
    private val materials = HashMap<String, Material?>()
    private val states = HashMap<String, MaterialState?>(preloadedStates)

    private fun isSamplerUsed(state: MaterialState, sampler: SamplerSpec): Boolean {
        return state.params.shaders.values.any { file -> materials[file]?.hasParameter(sampler.name) == true }
    }

    private fun selectCandidateFiles(params: MaterialParams, kind: MeshKind): List<String> {
        return when (kind) {
            MeshKind.INSTANCED -> listOfNotNull(params.shaders[INSTANCED_SHADER])
            MeshKind.MOTION -> listOfNotNull(params.shaders[MOTION_SHADER])
            MeshKind.MOTION_PASS -> listOfNotNull(params.shaders[MOTION_PASS_SHADER])
            MeshKind.FLOW -> listOfNotNull(params.shaders[FLOW_SHADER])
            MeshKind.IMPORTED -> listOfNotNull(params.shaders[MESH_SHADER], params.shaders[GENERATED_SHADER])
            MeshKind.GENERATED -> listOfNotNull(params.shaders[GENERATED_SHADER])
        }
    }

    private fun readPackage(path: String): ByteBuffer? {
        val payload = folder.readDirectOrNull(path) ?: return null
        val fault = payload.findMaterialFault(sceneEngine.backend) ?: return payload
        throw SceneLoadError("material $path ${fault.reason}", null)
    }

    fun resolveState(id: String): MaterialState? {
        return states.getOrPut(id) {
            val path = "$paramsRoot/$id.params.json"
            val text = folder.readOrNull(path) { readUtf8() }
            if (text == null) {
                logger.warn(LOG_TAG, "material params missing: $path")
                return@getOrPut null
            }
            parseMaterialParams(id, text).fold(
                onSuccess = ::MaterialState,
                onFailure = { t ->
                    logger.warn(LOG_TAG, "material params invalid: $path", t)
                    null
                },
            )
        }
    }

    fun resolveShader(
        params: MaterialParams,
        kind: MeshKind,
        priority: CompilerPriorityQueue,
    ): ShaderMaterial? {
        val files = selectCandidateFiles(params, kind)
        return files.firstNotNullOfOrNull { file ->
            val material = materials.getOrPut(file) {
                val path = "materials/$file.filamat"
                val key = params.shaderKeys[file] ?: "${folder.name}/$file"
                val created = sceneEngine.resolveMaterial(key) { readPackage(path) }
                if (created == null) logger.warn(LOG_TAG, "material file missing: $path")
                if (created != null) {
                    compileTracker.compileMaterial(
                        material = created,
                        kind = kind,
                        priority = priority,
                    )
                }
                created
            }
            material?.let { resolved -> ShaderMaterial(file, resolved) }
        }
    }

    suspend fun prepareBatch(
        requests: List<MaterialWarmRequest>,
        priority: CompilerPriorityQueue,
        dispatcher: CoroutineDispatcher,
    ) {
        val toRead = LinkedHashMap<String, PendingShaderLoad>()
        val cachedToBind = LinkedHashMap<String, PendingShaderLoad>()
        requests.forEach { request ->
            val state = resolveState(request.id) ?: return@forEach
            val file = selectCandidateFiles(state.params, request.kind).firstOrNull() ?: return@forEach
            if (file in materials || file in toRead || file in cachedToBind) return@forEach
            val key = state.params.shaderKeys[file] ?: "${folder.name}/$file"
            val entry = PendingShaderLoad(
                file = file,
                key = key,
                kind = request.kind,
                payload = null,
            )
            if (sceneEngine.hasMaterial(key)) {
                cachedToBind[file] = entry
            } else {
                toRead[file] = entry
            }
        }
        cachedToBind.values.forEach { entry ->
            val material = materials.getOrPut(entry.file) {
                sceneEngine.resolveMaterial(entry.key) { null }?.also { resolved ->
                    compileTracker.compileMaterial(
                        material = resolved,
                        kind = entry.kind,
                        priority = priority,
                    )
                }
            }
            if (material != null) yield()
        }
        if (toRead.isEmpty()) return
        val loaded = coroutineScope {
            toRead.values
                .map { entry ->
                    async(dispatcher) {
                        val payload = readPackage("materials/${entry.file}.filamat")
                        PendingShaderLoad(
                            file = entry.file,
                            key = entry.key,
                            kind = entry.kind,
                            payload = payload,
                        )
                    }
                }
                .awaitAll()
        }
        loaded.forEach { entry ->
            if (entry.file in materials) return@forEach
            val created = sceneEngine.resolveMaterial(entry.key) { entry.payload }
            if (created == null) logger.warn(LOG_TAG, "material file missing: materials/${entry.file}.filamat")
            if (created != null) {
                compileTracker.compileMaterial(
                    material = created,
                    kind = entry.kind,
                    priority = priority,
                )
            }
            materials[entry.file] = created
            yield()
        }
    }

    fun resolveBlending(id: String): String = resolveState(id)?.params?.blending.orEmpty()

    fun hasFlow(id: String): Boolean = resolveState(id)?.params?.shaders?.containsKey(FLOW_SHADER) == true

    fun hasMotion(id: String): Boolean = resolveState(id)?.params?.shaders?.containsKey(MOTION_SHADER) == true

    fun prepare(
        id: String,
        kind: MeshKind,
        priority: CompilerPriorityQueue,
    ) {
        val state = resolveState(id) ?: return
        resolveShader(
            params = state.params,
            kind = kind,
            priority = priority,
        )
    }

    suspend fun preloadImageArrays(dispatcher: CoroutineDispatcher) {
        val samplers = states.values
            .filterNotNull()
            .flatMap { state ->
                state.params.samplers.filter { sampler ->
                    val isArray = sampler.type == SAMPLER_ARRAY && sampler.textures.isNotEmpty()
                    isArray && isSamplerUsed(state, sampler)
                }
            }
        textureStore.preloadImageArrays(samplers, dispatcher)
    }

    fun buildImageArrays(id: String) {
        val state = resolveState(id) ?: return
        state.params.samplers
            .filter { sampler ->
                val isArray = sampler.type == SAMPLER_ARRAY && sampler.textures.isNotEmpty()
                isArray && isSamplerUsed(state, sampler)
            }
            .forEach(textureStore::resolveImageArray)
    }

    companion object {
        const val SAMPLER_ARRAY: String = "sampler2dArray"
        private const val LOG_TAG = "SceneKitMaterial"
        private const val GENERATED_SHADER = "generated"
        private const val MESH_SHADER = "mesh"
        private const val INSTANCED_SHADER = "instanced"
        private const val FLOW_SHADER = "flow"
        private const val MOTION_SHADER = "motion"
        private const val MOTION_PASS_SHADER = "motionPass"
    }
}

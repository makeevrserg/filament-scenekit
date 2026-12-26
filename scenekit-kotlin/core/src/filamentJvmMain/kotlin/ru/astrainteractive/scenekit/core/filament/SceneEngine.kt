package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine
import com.google.android.filament.Material
import com.google.android.filament.Texture
import com.google.android.filament.utils.KTX1Loader
import okio.ByteString
import okio.ByteString.Companion.toByteString
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.material.model.AstcBlockSize
import ru.astrainteractive.scenekit.core.model.SceneBackend
import ru.astrainteractive.scenekit.core.model.SceneRuntimeConfig
import ru.astrainteractive.scenekit.core.util.toDirectByteBuffer
import ru.astrainteractive.scenekit.core.util.toFilamentBackend
import java.nio.ByteBuffer
import kotlin.time.Duration.Companion.seconds
import kotlin.time.TimeSource

internal class SceneEngine(
    config: SceneRuntimeConfig,
    lane: RenderLane,
    private val logger: SceneLogger,
) : AutoCloseable {
    private val materials = HashMap<String, Material>()
    private val cubemaps = HashMap<ByteString, Texture>()
    private val activeStages = LinkedHashSet<SceneStage>()
    private val astcBlockSupport = HashMap<AstcBlockSize, Boolean>()
    private val blobCache = buildSceneBlobCache(config, logger)

    val backend: SceneBackend = config.backend
    val engine: Engine = Engine.Builder()
        .backend(config.backend.toFilamentBackend())
        .config(
            Engine.Config().apply {
                enableMultipleDirectionalLights = true
                jobSystemThreadCount = config.filamentWorkerThreads.toLong()
                sharedUboInitialSizeInBytes = SHARED_UBO_INITIAL_BYTES
            },
        )
        .feature("engine.color_grading.use_1d_lut", true)
        .feature("engine.enable_program_cache", true)
        .feature("backend.enable_priority_override_mitigation", false)
        .feature("backend.vulkan.enable_pipeline_cache_persistence", blobCache != null)
        .feature("backend.vulkan.enable_pipeline_cache_prewarming", true)
        .feature("backend.vulkan.enable_pipeline_dynamic_state", true)
        .blobCache(blobCache)
        .build()

    val outputRetirer: EngineOutputRetirer = EngineOutputRetirer(engine, lane)

    var isStalled: Boolean = false
        private set

    val isAstcSupported: Boolean
        get() = isAstcBlockSupported(AstcBlockSize.B4X4)

    fun isAstcBlockSupported(blockSize: AstcBlockSize): Boolean {
        return astcBlockSupport.getOrPut(blockSize) {
            val formats = when (blockSize) {
                AstcBlockSize.B4X4 -> listOf(
                    Texture.InternalFormat.RGBA_ASTC_4x4,
                    Texture.InternalFormat.SRGB8_ALPHA8_ASTC_4x4,
                )
                AstcBlockSize.B6X6 -> listOf(
                    Texture.InternalFormat.RGBA_ASTC_6x6,
                    Texture.InternalFormat.SRGB8_ALPHA8_ASTC_6x6,
                )
                AstcBlockSize.B8X8 -> listOf(
                    Texture.InternalFormat.RGBA_ASTC_8x8,
                    Texture.InternalFormat.SRGB8_ALPHA8_ASTC_8x8,
                )
            }
            formats.all { format -> Texture.isTextureFormatSupported(engine, format) }
        }
    }

    fun hasMaterial(key: String): Boolean = key in materials

    fun resolveMaterial(key: String, load: () -> ByteBuffer?): Material? {
        materials[key]?.let { cached -> return cached }
        val payload = load.invoke() ?: return null
        val material = Material.Builder()
            .payload(payload, payload.remaining())
            .build(engine)
        materials[key] = material
        return material
    }

    fun resolveCubemap(ktx: ByteArray): Texture {
        return resolveCubemap(ktx.toByteString().sha256(), ktx.toDirectByteBuffer())
    }

    fun resolveCubemap(hash: ByteString, buffer: ByteBuffer): Texture {
        return cubemaps.getOrPut(hash) {
            KTX1Loader.createTexture(engine, buffer.duplicate())
        }
    }

    fun registerStage(stage: SceneStage) {
        activeStages += stage
    }

    fun unregisterStage(stage: SceneStage) {
        activeStages -= stage
    }

    fun reclaimMemory() {
        activeStages.forEach { stage -> stage.renderer.reclaimTransientMemory() }
        engine.flush()
    }

    fun flushPipelineCache() {
        engine.flushPlatformPipelineCache()
    }

    fun formatPipelineCacheStats(): String = blobCache?.formatStats() ?: "blobCache=-"

    fun awaitBackend(): Boolean {
        if (isStalled) return false
        val started = TimeSource.Monotonic.markNow()
        val isDone = engine.flushAndWait(BACKEND_TIMEOUT.inWholeNanoseconds)
        isStalled = !isDone && started.elapsedNow() >= BACKEND_TIMEOUT
        return isDone
    }

    override fun close() {
        awaitBackend()
        if (isStalled) {
            logger.warn(LOG_TAG, "the graphics driver does not answer, so the engine stays in memory")
            return
        }
        activeStages.clear()
        outputRetirer.close()
        materials.values.forEach(engine::destroyMaterial)
        materials.clear()
        cubemaps.values.forEach(engine::destroyTexture)
        cubemaps.clear()
        engine.destroy()
    }

    fun interface Factory {
        operator fun invoke(): SceneEngine
    }

    private companion object {
        const val SHARED_UBO_INITIAL_BYTES = 65_536L
        const val LOG_TAG = "SceneKitEngine"
        val BACKEND_TIMEOUT = 60.seconds
    }
}

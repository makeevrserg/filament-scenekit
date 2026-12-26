package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine
import com.google.android.filament.Material
import com.google.android.filament.Texture
import com.google.android.filament.utils.KTX1Loader
import okio.ByteString
import okio.ByteString.Companion.toByteString
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.model.SceneBackend
import ru.astrainteractive.scenekit.core.model.SceneRuntimeConfig
import ru.astrainteractive.scenekit.core.util.toDirectByteBuffer
import ru.astrainteractive.scenekit.core.util.toFilamentBackend
import java.nio.ByteBuffer
import kotlin.time.Duration.Companion.seconds
import kotlin.time.TimeSource

internal class SceneEngine(
    config: SceneRuntimeConfig,
    private val logger: SceneLogger,
) : AutoCloseable {
    private val materials = HashMap<String, Material>()
    private val cubemaps = HashMap<ByteString, Texture>()
    private val pipelineCacheFile = buildPipelineCacheFile(config.backend, logger)

    val backend: SceneBackend = config.backend
    val engine: Engine = Engine.Builder()
        .backend(config.backend.toFilamentBackend())
        .config(
            Engine.Config().apply {
                enableMultipleDirectionalLights = true
                jobSystemThreadCount = config.filamentWorkerThreads.toLong()
            },
        )
        .feature("engine.color_grading.use_1d_lut", true)
        .feature("backend.enable_priority_override_mitigation", false)
        .feature("backend.vulkan.enable_pipeline_cache_persistence", pipelineCacheFile != null)
        .blobCache(pipelineCacheFile)
        .build()

    var isStalled: Boolean = false
        private set

    val isAstcSupported: Boolean by lazy {
        listOf(
            Texture.InternalFormat.RGBA_ASTC_4x4,
            Texture.InternalFormat.SRGB8_ALPHA8_ASTC_4x4,
        ).all { format -> Texture.isTextureFormatSupported(engine, format) }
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

    fun formatPipelineCacheStats(): String = pipelineCacheFile?.formatStats() ?: "pipelineCache=-"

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
        const val LOG_TAG = "SceneKitEngine"
        val BACKEND_TIMEOUT = 60.seconds
    }
}

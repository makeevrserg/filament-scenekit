package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.model.SceneBackend
import com.flipperdevices.scenekit.core.model.SceneRuntimeConfig
import com.flipperdevices.scenekit.core.util.direct
import com.google.android.filament.Engine
import com.google.android.filament.Material
import com.google.android.filament.Texture
import com.google.android.filament.utils.KTX1Loader
import java.nio.ByteBuffer
import okio.ByteString
import okio.ByteString.Companion.toByteString

internal class SceneEngine(config: SceneRuntimeConfig) : AutoCloseable {
    val engine: Engine = buildEngine(config.backend, config.filamentWorkerThreads)
    private val materials = HashMap<String, Material>()
    private val cubemaps = HashMap<ByteString, Texture>()
    val isAstcSupported: Boolean by lazy {
        listOf(Texture.InternalFormat.RGBA_ASTC_4x4, Texture.InternalFormat.SRGB8_ALPHA8_ASTC_4x4).all { format -> Texture.isTextureFormatSupported(engine, format) }
    }

    fun resolveMaterial(key: String, load: () -> ByteBuffer?): Material? = materials[key] ?: load()?.let { payload ->
        Material.Builder().payload(payload, payload.remaining()).build(engine).also { material -> materials[key] = material }
    }

    fun resolveCubemap(ktx: ByteArray): Texture = cubemaps.getOrPut(ktx.toByteString().sha256()) {
        KTX1Loader.createTexture(engine, direct(ktx))
    }

    override fun close() {
        materials.values.forEach(engine::destroyMaterial)
        materials.clear()
        cubemaps.values.forEach(engine::destroyTexture)
        cubemaps.clear()
        engine.destroy()
    }

    private companion object {
        fun buildEngine(backend: SceneBackend, workerThreads: Int): Engine {
            return Engine.Builder()
                .backend(backend.toFilamentBackend())
                .config(
                    Engine.Config().apply {
                        enableMultipleDirectionalLights = true
                        jobSystemThreadCount = workerThreads.toLong()
                    },
                )
                .feature("engine.color_grading.use_1d_lut", true)
                .feature("backend.enable_priority_override_mitigation", false)
                .applyPlatformBackend(backend)
                .build()
        }

        fun SceneBackend.toFilamentBackend(): Engine.Backend = when (this) {
            SceneBackend.OpenGl -> Engine.Backend.OPENGL
            SceneBackend.Metal -> Engine.Backend.METAL
            is SceneBackend.Vulkan -> Engine.Backend.VULKAN
        }
    }
}

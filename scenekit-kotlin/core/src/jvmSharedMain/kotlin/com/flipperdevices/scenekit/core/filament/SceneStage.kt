package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.model.RenderSettings
import com.flipperdevices.scenekit.core.stats.FramePacer
import com.flipperdevices.scenekit.core.stats.FrameStatsCollector
import com.google.android.filament.Camera
import com.google.android.filament.Engine
import com.google.android.filament.EntityManager
import com.google.android.filament.Renderer
import com.google.android.filament.Scene
import com.google.android.filament.SwapChain
import com.google.android.filament.View


internal class SceneStage(val engine: Engine, scalesInView: Boolean) : AutoCloseable {
    val renderer: Renderer = engine.createRenderer()
    val scene: Scene = engine.createScene()
    private val cameraEntity = EntityManager.get().create()
    val camera: Camera = engine.createCamera(cameraEntity)
    val view: View = engine.createView().also {
        it.scene = scene
        it.camera = camera
        it.isPostProcessingEnabled = true
        it.setScreenSpaceRefractionEnabled(true)
    }

    var settings = RenderSettings()
    val frameStats = FrameStatsCollector()
    val pacer = FramePacer(frameStats)
    private val settingsApplier = RenderSettingsApplier(view, renderer, scalesInView)
    private val resolutionScale = FloatArray(2)
    private val gpuHistory by lazy { Array(minOf(renderer.maxFrameHistorySize, GPU_HISTORY_FRAMES).coerceAtLeast(1)) { Renderer.FrameInfo() } }

    init {
        setClearColor(floatArrayOf(0f, 0f, 0f, 1f))
        frameStats.resolutionScale = { view.getLastDynamicResolutionScale(resolutionScale)[0] }
        frameStats.gpuFrameMillis = ::recentGpuFrameMillis
    }

    fun beginFrame(swapChain: SwapChain, vsyncNanos: Long): Boolean {
        settingsApplier.apply(settings, frameStats.vsyncNanos)
        val accepted = renderer.beginFrame(swapChain, vsyncNanos)
        if (!accepted) frameStats.dropped()
        return accepted
    }

    private fun recentGpuFrameMillis(): Float? {
        val count = minOf(renderer.getFrameInfoHistory(gpuHistory), gpuHistory.size)
        var total = 0L
        var valid = 0
        for (i in 0 until count) {
            val duration = gpuHistory[i].gpuFrameDuration
            if (duration > 0) {
                total += duration
                valid++
            }
        }
        return if (valid == 0) null else total / NANOS_PER_MILLI / valid
    }

    fun setClearColor(rgba: FloatArray) {
        renderer.clearOptions = Renderer.ClearOptions().apply {
            clear = true
            clearColor = doubleArrayOf(rgba[0].toDouble(), rgba[1].toDouble(), rgba[2].toDouble(), rgba[3].toDouble())
        }
    }

    override fun close() {
        engine.destroyRenderer(renderer)
        engine.destroyView(view)
        engine.destroyScene(scene)
        engine.destroyCameraComponent(cameraEntity)
    }

    companion object {
        private const val GPU_HISTORY_FRAMES = 8
        private const val NANOS_PER_MILLI = 1_000_000f

        fun createEngine(backend: Engine.Backend, workerThreads: Int): Engine = Engine.Builder().backend(backend)
            .config(
                Engine.Config().apply {
                    enableMultipleDirectionalLights = true
                    jobSystemThreadCount = workerThreads.toLong()
                },
            )
            .feature("backend.disable_parallel_shader_compile", true)
            .feature("engine.color_grading.use_1d_lut", true)
            .build()
    }
}

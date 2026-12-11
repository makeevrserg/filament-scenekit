package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.model.RenderSettings
import com.flipperdevices.scenekit.core.stats.FrameStatsCollector
import com.google.android.filament.Camera
import com.google.android.filament.Engine
import com.google.android.filament.EntityManager
import com.google.android.filament.Renderer
import com.google.android.filament.Scene
import com.google.android.filament.SwapChain
import com.google.android.filament.View
import com.google.android.filament.Viewport
import kotlin.math.tan

internal class SceneStage(val sceneEngine: SceneEngine, scalesInView: Boolean) : AutoCloseable {
    val engine: Engine = sceneEngine.engine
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
        private set
    val frameStats = FrameStatsCollector()
    private val settingsApplier = RenderSettingsApplier(view, renderer, scalesInView)
    private val resolutionScale = FloatArray(2)
    private var lens = Lens(DEFAULT_YFOV, DEFAULT_NEAR, DEFAULT_FAR)
    private var frameHeightPixels = 0
    var isStale = true
        private set
    val frameHeight: Int get() = if (frameHeightPixels > 0) frameHeightPixels else view.viewport.height
    private val gpuHistory by lazy { Array(minOf(renderer.maxFrameHistorySize, GPU_HISTORY_FRAMES).coerceAtLeast(1)) { Renderer.FrameInfo() } }

    init {
        setClearColor(floatArrayOf(0f, 0f, 0f, 1f))
        frameStats.resolutionScale = { view.getLastDynamicResolutionScale(resolutionScale)[0] }
        frameStats.gpuFrameMillis = ::recentGpuFrameMillis
    }

    private fun updateProjection() {
        val viewport = view.viewport
        val near = lens.near.toDouble()
        val far = lens.far.toDouble()
        if (viewport.height <= 0) {
            camera.setProjection(Math.toDegrees(lens.yfov.toDouble()), DEFAULT_ASPECT, near, far, Camera.Fov.VERTICAL)
        } else {
            val frameHeight = if (frameHeightPixels > 0) frameHeightPixels else viewport.height
            val top = near * tan(lens.yfov / 2.0) * viewport.height / frameHeight
            val right = top * viewport.width / viewport.height
            camera.setProjection(Camera.Projection.PERSPECTIVE, -right, right, -top, top, near, far)
        }
        isStale = true
    }

    fun updateSettings(value: RenderSettings) {
        if (value == settings) return
        settings = value
        frameStats.debugLogs = value.debugLogs
        isStale = true
    }

    fun setViewport(width: Int, height: Int) {
        val current = view.viewport
        if (current.width == width && current.height == height) return
        view.viewport = Viewport(0, 0, width, height)
        updateProjection()
    }

    fun setLens(yfovRadians: Float, near: Float, far: Float) {
        val value = Lens(yfovRadians, near, far)
        if (value == lens) return
        lens = value
        updateProjection()
    }

    fun setFrameHeight(pixels: Int) {
        if (pixels == frameHeightPixels) return
        frameHeightPixels = pixels
        updateProjection()
    }

    fun markStale() {
        isStale = true
    }

    fun markPresented() {
        isStale = false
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
        isStale = true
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
        EntityManager.get().destroy(cameraEntity)
    }

    private data class Lens(val yfov: Float, val near: Float, val far: Float)

    companion object {
        private const val DEFAULT_YFOV = (Math.PI / 3).toFloat()
        private const val DEFAULT_NEAR = 0.1f
        private const val DEFAULT_FAR = 1000f
        private const val DEFAULT_ASPECT = 9.0 / 16.0
        private const val GPU_HISTORY_FRAMES = 8
        private const val NANOS_PER_MILLI = 1_000_000f
    }
}

package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Camera
import com.google.android.filament.Engine
import com.google.android.filament.EntityManager
import com.google.android.filament.Renderer
import com.google.android.filament.Scene
import com.google.android.filament.SwapChain
import com.google.android.filament.View
import com.google.android.filament.Viewport
import ru.astrainteractive.scenekit.core.geometry.model.CameraLens
import ru.astrainteractive.scenekit.core.geometry.model.ViewCamera
import ru.astrainteractive.scenekit.core.model.RenderSettings
import ru.astrainteractive.scenekit.core.pacing.api.GpuFrameMetricsProvider
import ru.astrainteractive.scenekit.core.pacing.memory.FrameStatsCollector
import kotlin.math.tan
import kotlin.time.Duration
import kotlin.time.Duration.Companion.nanoseconds

internal class SceneStage(
    val sceneEngine: SceneEngine,
    val frameStats: FrameStatsCollector,
    settingsApplierFactory: RenderSettingsApplier.Factory,
    scalesInView: Boolean,
) : GpuFrameMetricsProvider, AutoCloseable {
    private val cameraEntity = EntityManager.get().create()
    private val resolutionScale = FloatArray(2)
    private var lens = CameraLens(
        yfov = DEFAULT_YFOV,
        near = DEFAULT_NEAR,
        far = DEFAULT_FAR,
    )
    private var viewCamera: ViewCamera? = null
    private var frameHeightPixels = 0
    private val gpuHistory: Array<Renderer.FrameInfo> by lazy {
        val count = minOf(renderer.maxFrameHistorySize, GPU_HISTORY_FRAMES).coerceAtLeast(1)
        Array(count) { Renderer.FrameInfo() }
    }

    val engine: Engine = sceneEngine.engine
    val renderer: Renderer = engine.createRenderer()
    val scene: Scene = engine.createScene()
    val camera: Camera = engine.createCamera(cameraEntity)
    val view: View = engine.createView().also { created ->
        created.scene = scene
        created.camera = camera
        created.isPostProcessingEnabled = true
        created.setScreenSpaceRefractionEnabled(false)
    }
    private val settingsApplier: RenderSettingsApplier = settingsApplierFactory.invoke(
        view = view,
        renderer = renderer,
        scalesInView = scalesInView,
    )

    val motionPasses: MutableList<MotionPass> = ArrayList()

    var settings: RenderSettings = RenderSettings.DEFAULT
        private set
    var isStale: Boolean = true
        private set
    val frameHeight: Int
        get() = if (frameHeightPixels > 0) frameHeightPixels else view.viewport.height

    private fun updateProjection() {
        isStale = true
        val placed = viewCamera
        if (placed != null) {
            camera.setCustomProjection(
                placed.projection,
                placed.near,
                placed.far,
            )
            return
        }
        val viewport = view.viewport
        val near = lens.near.toDouble()
        val far = lens.far.toDouble()
        if (viewport.height <= 0) {
            camera.setProjection(
                Math.toDegrees(lens.yfov.toDouble()),
                DEFAULT_ASPECT,
                near,
                far,
                Camera.Fov.VERTICAL,
            )
        } else {
            val activeHeight = if (frameHeightPixels > 0) frameHeightPixels else viewport.height
            val top = near * tan(lens.yfov / 2.0) * viewport.height / activeHeight
            val right = top * viewport.width / viewport.height
            camera.setProjection(
                Camera.Projection.PERSPECTIVE,
                -right,
                right,
                -top,
                top,
                near,
                far,
            )
        }
    }

    override fun readResolutionScale(): Float = view.getLastDynamicResolutionScale(resolutionScale)[0]

    override fun readGpuFrameDuration(): Duration? {
        val count = minOf(renderer.getFrameInfoHistory(gpuHistory), gpuHistory.size)
        val validNanos = gpuHistory
            .take(count)
            .map(Renderer.FrameInfo::gpuFrameDuration)
            .filter { duration -> duration > 0L }
        if (validNanos.isEmpty()) return null
        return validNanos.sum().div(validNanos.size).nanoseconds
    }

    fun updateSettings(value: RenderSettings) {
        if (value == settings) return
        settings = value
        frameStats.updateDebugLogs(value.debugLogs)
        isStale = true
    }

    fun setViewport(
        left: Int,
        bottom: Int,
        width: Int,
        height: Int,
    ) {
        val current = view.viewport
        val isSame = current.left == left &&
            current.bottom == bottom &&
            current.width == width &&
            current.height == height
        if (isSame) return
        val previousArea = current.width.toLong() * current.height.toLong()
        val nextArea = width.toLong() * height.toLong()
        val isViewportShrink = previousArea > 0L &&
            nextArea > 0L &&
            nextArea * VIEWPORT_SHRINK_DENOMINATOR <= previousArea * VIEWPORT_SHRINK_NUMERATOR
        view.viewport = Viewport(
            left,
            bottom,
            width,
            height,
        )
        if (isViewportShrink) view.resetPlatformDynamicResolutionScale()
        updateProjection()
    }

    fun setViewport(width: Int, height: Int) {
        setViewport(
            left = 0,
            bottom = 0,
            width = width,
            height = height,
        )
    }

    fun setLens(
        yfovRadians: Float,
        near: Float,
        far: Float,
    ) {
        val value = CameraLens(
            yfov = yfovRadians,
            near = near,
            far = far,
        )
        if (value == lens) return
        lens = value
        updateProjection()
    }

    fun setCameraModel(matrix: FloatArray) {
        if (viewCamera == null) camera.setModelMatrix(matrix)
    }

    fun setViewCamera(value: ViewCamera) {
        viewCamera = value
        camera.setModelMatrix(value.model)
        updateProjection()
    }

    fun setFrameHeight(pixels: Int) {
        if (pixels == frameHeightPixels) return
        frameHeightPixels = pixels
        updateProjection()
    }

    fun setStale(stale: Boolean) {
        isStale = stale
    }

    fun renderMotionPasses(target: Renderer) {
        motionPasses.forEach { pass -> if (pass.isEnabled) target.render(pass.view) }
    }

    fun beginFrame(swapChain: SwapChain, frameTime: Duration): Boolean {
        settingsApplier.apply(settings, frameStats.vsyncPeriod)
        val isAccepted = renderer.beginFrame(swapChain, frameTime.inWholeNanoseconds)
        if (isAccepted) renderMotionPasses(renderer) else frameStats.recordDropped()
        return isAccepted
    }

    fun setClearColor(rgba: FloatArray) {
        isStale = true
        val options = Renderer.ClearOptions()
        options.clear = true
        options.discard = true
        options.clearColor = doubleArrayOf(
            rgba[0].toDouble(),
            rgba[1].toDouble(),
            rgba[2].toDouble(),
            rgba[3].toDouble(),
        )
        renderer.clearOptions = options
    }

    override fun close() {
        sceneEngine.unregisterStage(this)
        engine.destroyRenderer(renderer)
        engine.destroyView(view)
        engine.destroyScene(scene)
        engine.destroyCameraComponent(cameraEntity)
        EntityManager.get().destroy(cameraEntity)
    }

    init {
        sceneEngine.registerStage(this)
        setClearColor(
            floatArrayOf(
                0f,
                0f,
                0f,
                1f,
            ),
        )
    }

    private companion object {
        val DEFAULT_YFOV = Math.PI.div(3).toFloat()
        const val DEFAULT_NEAR = 0.1f
        const val DEFAULT_FAR = 1000f
        const val DEFAULT_ASPECT = 9.0 / 16.0
        const val GPU_HISTORY_FRAMES = 8
        const val VIEWPORT_SHRINK_NUMERATOR = 85L
        const val VIEWPORT_SHRINK_DENOMINATOR = 100L
    }
}

package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFEngine
import cnames.structs.SKFStage
import kotlinx.cinterop.CPointer
import ru.astrainteractive.scenekit.filamentapple.skf_stage_create
import ru.astrainteractive.scenekit.filamentapple.skf_stage_destroy
import ru.astrainteractive.scenekit.filamentapple.skf_stage_set_frustum
import ru.astrainteractive.scenekit.filamentapple.skf_stage_set_vertical_fov
import ru.astrainteractive.scenekit.filamentapple.skf_stage_set_viewport
import kotlin.math.PI
import kotlin.math.tan

internal class SceneStage(val engine: CPointer<SKFEngine>) {
    val stage: CPointer<SKFStage> = checkNotNull(skf_stage_create(engine)) { "Filament could not create a stage" }
    var isStale: Boolean = true
    private var yfov: Float = PI.div(DEFAULT_YFOV_DIVISOR).toFloat()
    private var near: Float = DEFAULT_NEAR
    private var far: Float = DEFAULT_FAR
    private var viewportWidth: Int = 0
    private var viewportHeight: Int = 0

    private fun updateProjection() {
        val nearPlane = near.toDouble()
        val farPlane = far.toDouble()
        if (viewportHeight <= 0) {
            val degrees = yfov.toDouble() * DEGREES_PER_HALF_TURN / PI
            skf_stage_set_vertical_fov(
                stage,
                degrees,
                FALLBACK_ASPECT,
                nearPlane,
                farPlane,
            )
        } else {
            val top = nearPlane * tan(yfov.toDouble() / 2)
            val right = top * viewportWidth / viewportHeight
            skf_stage_set_frustum(
                stage,
                -right,
                right,
                -top,
                top,
                nearPlane,
                farPlane,
            )
        }
        isStale = true
    }

    fun setViewport(width: Int, height: Int) {
        if (width == viewportWidth && height == viewportHeight) return
        viewportWidth = width
        viewportHeight = height
        skf_stage_set_viewport(
            stage,
            width.toUInt(),
            height.toUInt(),
        )
        updateProjection()
    }

    fun setLens(yfov: Float, near: Float, far: Float) {
        if (yfov == this.yfov && near == this.near && far == this.far) return
        this.yfov = yfov
        this.near = near
        this.far = far
        updateProjection()
    }

    fun close() {
        skf_stage_destroy(stage)
    }

    private companion object {
        const val DEFAULT_YFOV_DIVISOR = 3.0
        const val DEFAULT_NEAR = 0.1f
        const val DEFAULT_FAR = 1_000f
        const val DEGREES_PER_HALF_TURN = 180.0
        const val FALLBACK_ASPECT = 9.0 / 16.0
    }
}

package ru.astrainteractive.scenekit.core.filament

import android.view.Surface
import android.view.SurfaceHolder
import android.view.SurfaceView
import kotlinx.coroutines.runBlocking
import ru.astrainteractive.scenekit.core.pacing.model.LoadMilestone
import kotlin.time.TimeSource

internal class SurfaceHolderSceneBinding(
    scene: SceneKitScene,
    private val view: SurfaceView,
    frameHeight: Int,
    viewportCropWidth: Int,
    viewportCropHeight: Int,
    isVisible: Boolean,
) : SceneViewBinding(
    scene = scene,
    frameHeight = frameHeight,
    viewportCropWidth = viewportCropWidth,
    viewportCropHeight = viewportCropHeight,
    isVisible = isVisible,
), SurfaceHolder.Callback {
    private fun bind(
        surface: Surface,
        width: Int,
        height: Int,
    ) {
        if (!isBinding || width <= 0 || height <= 0) return
        val boundFrameHeight = selectFrameHeight(height)
        val cropWidth = currentViewportCropWidth
        val cropHeight = currentViewportCropHeight
        scene.driver.executor.runOnLane {
            scene.target.bindOutput(
                next = SceneOutput.Holder(surface),
                width = width,
                height = height,
                frameHeight = boundFrameHeight,
                attachment = attachment,
                viewportCropWidth = cropWidth,
                viewportCropHeight = cropHeight,
            )
        }
        scene.driver.drawWhenLoaded()
    }

    private fun unbindAndWait(surface: Surface) {
        val unbinding = scene.driver.executor.runOnLaneEvenClosed {
            scene.target.unbindOutput(SceneOutput.Holder(surface))
        }
        runBlocking { unbinding.join() }
    }

    override fun listen() {
        view.holder.addCallback(this)
    }

    override fun bindAvailableSurface() {
        val holder = view.holder
        if (!holder.surface.isValid) return
        val frame = holder.surfaceFrame
        bind(
            surface = holder.surface,
            width = frame.width(),
            height = frame.height(),
        )
    }

    override fun unbindSurface() {
        view.holder.removeCallback(this)
        unbindAndWait(view.holder.surface)
    }

    override fun surfaceCreated(holder: SurfaceHolder) {
        if (!isBinding) return
        val availableAt = TimeSource.Monotonic.markNow()
        scene.driver.executor.runOnLane {
            scene.target.timing.recordMilestone(LoadMilestone.SURFACE_AVAILABLE, availableAt)
        }
    }

    override fun surfaceChanged(
        holder: SurfaceHolder,
        format: Int,
        width: Int,
        height: Int,
    ) {
        bind(
            surface = holder.surface,
            width = width,
            height = height,
        )
    }

    override fun surfaceDestroyed(holder: SurfaceHolder) {
        unbindAndWait(holder.surface)
    }
}

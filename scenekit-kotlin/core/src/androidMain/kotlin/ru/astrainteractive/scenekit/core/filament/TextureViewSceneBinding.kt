package ru.astrainteractive.scenekit.core.filament

import android.graphics.SurfaceTexture
import android.view.TextureView
import ru.astrainteractive.scenekit.core.pacing.model.LoadMilestone
import kotlin.time.TimeSource

internal class TextureViewSceneBinding(
    scene: SceneKitScene,
    private val view: TextureView,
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
), TextureView.SurfaceTextureListener {
    private fun bind(
        texture: SurfaceTexture,
        width: Int,
        height: Int,
    ) {
        if (!isBinding || width <= 0 || height <= 0) return
        val boundFrameHeight = selectFrameHeight(height)
        val cropWidth = currentViewportCropWidth
        val cropHeight = currentViewportCropHeight
        scene.driver.executor.runOnLane {
            scene.target.bindOutput(
                next = SceneOutput.Texture(texture),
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

    override fun listen() {
        view.surfaceTextureListener = this
        if (!view.isAvailable) return
        val availableAt = TimeSource.Monotonic.markNow()
        scene.driver.executor.runOnLane {
            scene.target.timing.recordMilestone(LoadMilestone.SURFACE_AVAILABLE, availableAt)
        }
    }

    override fun bindAvailableSurface() {
        val texture = view.surfaceTexture?.takeIf { view.isAvailable } ?: return
        bind(
            texture = texture,
            width = view.width,
            height = view.height,
        )
    }

    override fun unbindSurface() {
        val texture = view.surfaceTexture ?: return
        scene.driver.executor.runOnLaneEvenClosed {
            scene.target.unbindOutput(SceneOutput.Texture(texture))
        }
    }

    override fun onSurfaceTextureAvailable(
        texture: SurfaceTexture,
        width: Int,
        height: Int,
    ) {
        if (!isBinding) return
        val availableAt = TimeSource.Monotonic.markNow()
        scene.driver.executor.runOnLane {
            scene.target.timing.recordMilestone(LoadMilestone.SURFACE_AVAILABLE, availableAt)
        }
        bind(
            texture = texture,
            width = width,
            height = height,
        )
    }

    override fun onSurfaceTextureSizeChanged(
        texture: SurfaceTexture,
        width: Int,
        height: Int,
    ) {
        bind(
            texture = texture,
            width = width,
            height = height,
        )
    }

    override fun onSurfaceTextureDestroyed(texture: SurfaceTexture): Boolean {
        scene.driver.executor.runOnLaneEvenClosed { scene.target.releaseTexture(texture) }
        return false
    }

    override fun onSurfaceTextureUpdated(texture: SurfaceTexture) {
        if (!isBinding || scene.target.isFrameShown.value) return
        val shownAt = TimeSource.Monotonic.markNow()
        val textureTimestampNanos = texture.timestamp
        scene.driver.executor.runOnLane {
            val isAccepted = scene.target.markFrameShown(
                shownAt = shownAt,
                attachment = attachment,
                textureTimestampNanos = textureTimestampNanos,
            )
            if (!isAccepted) scene.driver.markDirty()
        }
    }
}

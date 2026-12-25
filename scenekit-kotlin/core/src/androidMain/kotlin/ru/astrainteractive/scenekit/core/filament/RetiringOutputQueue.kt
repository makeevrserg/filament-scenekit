package ru.astrainteractive.scenekit.core.filament

import android.graphics.SurfaceTexture
import com.google.android.filament.Engine
import com.google.android.filament.Fence
import com.google.android.filament.NativeWindowReference
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlin.time.Duration.Companion.milliseconds

internal class RetiringOutputQueue(
    private val engine: Engine,
    private val lane: RenderLane,
) {
    private val retiring = ArrayList<RetiringOutput>()
    private var isPollingRetired = false

    fun retire(window: NativeWindowReference?, previous: SceneOutput.Texture) {
        val fence = engine.createFence()
        engine.flush()
        retiring += RetiringOutput(
            window = window,
            output = previous,
            fence = fence,
        )
        if (isPollingRetired) return
        isPollingRetired = true
        lane.laneScope.launch {
            try {
                while (retiring.isNotEmpty()) {
                    delay(RETIRE_POLL_INTERVAL)
                    val iterator = retiring.iterator()
                    while (iterator.hasNext()) {
                        val item = iterator.next()
                        if (item.fence.wait(Fence.Mode.FLUSH, 0L) == Fence.FenceStatus.TIMEOUT_EXPIRED) continue
                        iterator.remove()
                        item.finish(engine)
                    }
                }
            } finally {
                isPollingRetired = false
            }
        }
    }

    fun releaseTexture(texture: SurfaceTexture) {
        val pending = retiring.firstOrNull { item -> item.output.texture === texture }
        if (pending == null) texture.release() else pending.scheduleTextureRelease(texture)
    }

    fun finishBlocking(texture: SurfaceTexture? = null) {
        val iterator = retiring.iterator()
        while (iterator.hasNext()) {
            val item = iterator.next()
            if (texture != null && item.output.texture !== texture) continue
            iterator.remove()
            item.fence.wait(Fence.Mode.FLUSH)
            item.finish(engine)
        }
    }

    private companion object {
        val RETIRE_POLL_INTERVAL = 4.milliseconds
    }
}

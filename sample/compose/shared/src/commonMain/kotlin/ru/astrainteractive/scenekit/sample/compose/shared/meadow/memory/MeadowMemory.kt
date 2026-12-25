package ru.astrainteractive.scenekit.sample.compose.shared.meadow.memory

import androidx.compose.ui.geometry.Offset
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowFrame
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPose
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowState
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowTilt
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.util.advance
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.util.buildInitialMeadow
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.util.computeCameraOffset
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.util.move
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.util.press
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.util.release
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.util.tiltCamera
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.util.trackTilt
import kotlin.time.Duration
import kotlin.time.TimeSource

internal class MeadowMemory {
    private val mutableState = MutableStateFlow(buildInitialMeadow())
    val state: StateFlow<MeadowState> = mutableState.asStateFlow()

    val clock = MeadowClock(TimeSource.Monotonic)

    private var deviceTilt: MeadowTilt? = null

    fun press(frame: MeadowFrame, pointer: Offset) {
        mutableState.update { meadow -> meadow.release(velocity = null, sheepYaw = 0f).press(frame, pointer) }
    }

    fun move(pointer: Offset, touchSlop: Float) {
        mutableState.update { meadow -> meadow.move(pointer, touchSlop) }
    }

    fun release(velocity: Offset?, sheepYaw: Float) {
        mutableState.update { meadow -> meadow.release(velocity, sheepYaw) }
    }

    fun tilt(pose: MeadowPose) {
        val isFrozen = state.value.touch != null
        val tracked = trackTilt(
            previous = deviceTilt,
            pose = pose,
            isFrozen = isFrozen
        )
        deviceTilt = tracked
        if (isFrozen) return
        mutableState.update { meadow -> meadow.tiltCamera(tracked.computeCameraOffset()) }
    }

    fun advance(step: Duration) {
        mutableState.update { meadow -> meadow.advance(step) }
    }
}

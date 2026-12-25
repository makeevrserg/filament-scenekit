package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import androidx.compose.ui.geometry.Offset
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowFrame
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPoint
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowProjection
import kotlin.math.cos
import kotlin.math.sin

internal fun projectPoint(frame: MeadowFrame, point: MeadowPoint): MeadowProjection {
    val pitch = frame.computePitch()
    val yaw = frame.computeYaw()
    val side = point.x - frame.camera.x
    val rise = point.y - CAMERA_HEIGHT - frame.camera.y
    val right = side * cos(yaw) - point.z * sin(yaw)
    val behind = side * sin(yaw) + point.z * cos(yaw)
    val up = rise * cos(pitch) + behind * sin(pitch)
    val forward = rise * sin(pitch) - behind * cos(pitch)
    val pixelsPerMeter = frame.computeFocalLength() / forward
    return MeadowProjection(
        center = Offset(
            x = frame.width / 2f + right * pixelsPerMeter,
            y = frame.height / 2f - up * pixelsPerMeter
        ),
        pixelsPerMeter = pixelsPerMeter
    )
}

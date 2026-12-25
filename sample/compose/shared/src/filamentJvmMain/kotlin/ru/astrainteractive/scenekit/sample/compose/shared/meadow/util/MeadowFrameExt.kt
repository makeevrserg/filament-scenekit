package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import androidx.compose.ui.geometry.Offset
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowBigCloud
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowFrame
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowRay
import kotlin.math.cos
import kotlin.math.sin

private const val BIG_CLOUD_DEPTH = 330f
private const val ARTWORK_HEIGHT = 2341f
private const val FAR_CLOUD_SPEED = BIG_CLOUD_SPAN / 150f
private const val NEAR_CLOUD_SPEED = BIG_CLOUD_SPAN / 120f

private val BIG_CLOUDS = listOf(
    MeadowBigCloud(
        homeX = -175f,
        centerY = 435f,
        halfWidth = 363f,
        halfHeight = 187f,
        speed = FAR_CLOUD_SPEED
    ),
    MeadowBigCloud(
        homeX = 410f,
        centerY = 500f,
        halfWidth = 480f,
        halfHeight = 215f,
        speed = NEAR_CLOUD_SPEED
    ),
    MeadowBigCloud(
        homeX = -1500f,
        centerY = 512.5f,
        halfWidth = 351f,
        halfHeight = 157f,
        speed = FAR_CLOUD_SPEED
    ),
    MeadowBigCloud(
        homeX = -1100f,
        centerY = 475f,
        halfWidth = 372f,
        halfHeight = 192f,
        speed = NEAR_CLOUD_SPEED
    )
)

internal fun MeadowFrame.computeFocalLength(): Float = frameHeight / 2f / CAMERA_HALF_FOV_TAN

internal fun MeadowFrame.computePitch(): Float = CAMERA_REST_PITCH - camera.y / CAMERA_FOCUS_DEPTH

internal fun MeadowFrame.computeYaw(): Float = camera.x / CAMERA_FOCUS_DEPTH

internal fun MeadowFrame.buildRay(pointer: Offset): MeadowRay {
    val focalLength = computeFocalLength()
    val right = (pointer.x - width / 2f) / focalLength
    val up = (height / 2f - pointer.y) / focalLength
    val pitch = computePitch()
    val yaw = computeYaw()
    val ahead = cos(pitch) - up * sin(pitch)
    val forward = right * sin(yaw) + ahead * cos(yaw)
    return MeadowRay(
        eyeX = camera.x,
        eyeY = CAMERA_HEIGHT + camera.y,
        slopeX = (right * cos(yaw) - ahead * sin(yaw)) / forward,
        slopeY = (sin(pitch) + up * cos(pitch)) / forward
    )
}

internal fun MeadowFrame.isBigCloudAt(pointer: Offset): Boolean {
    val skyPoint = buildRay(pointer).computePointAt(BIG_CLOUD_DEPTH)
    val restCenter = projectPoint(copy(camera = Offset.Zero), skyPoint).center
    val scale = ARTWORK_HEIGHT / frameHeight
    val point = Offset(
        x = (restCenter.x - width / 2f) * scale,
        y = (restCenter.y - height / 2f) * scale + ARTWORK_HEIGHT / 2f
    )
    return BIG_CLOUDS.any { cloud -> cloud.isHit(point, playedTime) }
}

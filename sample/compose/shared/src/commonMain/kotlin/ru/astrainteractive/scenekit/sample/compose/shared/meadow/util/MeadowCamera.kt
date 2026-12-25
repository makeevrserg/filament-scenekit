package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import kotlin.math.PI
import kotlin.math.tan

private const val HALF_TURN_DEGREES = 180.0
private const val PITCH_DEGREES = 0.6
private const val HALF_FOV_DEGREES = 21.3

internal const val CAMERA_HEIGHT = 2.76f
internal const val CAMERA_LIMIT_X = 0.48f
internal const val CAMERA_LIMIT_Y = 0.14f
internal const val CAMERA_FOCUS_DEPTH = 24f
internal val CAMERA_REST_PITCH = (PITCH_DEGREES * PI / HALF_TURN_DEGREES).toFloat()
internal val CAMERA_HALF_FOV_TAN = tan(HALF_FOV_DEGREES * PI / HALF_TURN_DEGREES).toFloat()

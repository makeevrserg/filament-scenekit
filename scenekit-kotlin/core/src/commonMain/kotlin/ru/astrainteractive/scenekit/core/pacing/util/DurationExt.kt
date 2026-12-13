package ru.astrainteractive.scenekit.core.pacing.util

import kotlin.time.Duration

private const val NANOS_PER_TENTH_MILLI = 100_000L
private const val TENTHS_PER_MILLI = 10L

internal fun Duration.formatMillis(): String {
    val tenths = inWholeNanoseconds / NANOS_PER_TENTH_MILLI
    return "${tenths / TENTHS_PER_MILLI}.${tenths % TENTHS_PER_MILLI}"
}

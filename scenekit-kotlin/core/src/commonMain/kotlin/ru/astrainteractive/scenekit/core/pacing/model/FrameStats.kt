package ru.astrainteractive.scenekit.core.pacing.model

import kotlin.time.Duration

public data class FrameStats(
    val window: Duration,
    val framesRendered: Int,
    val framesDropped: Int,
    val framesCapped: Int,
    val missedVsyncs: Int,
    val averageFps: Float,
    val frameTimeP50: Duration,
    val frameTimeP95: Duration,
    val frameTimeMax: Duration,
    val renderThreadAverage: Duration,
    val renderThreadMax: Duration,
    val resolutionScale: Float?,
    val gpuFrameDuration: Duration?,
)

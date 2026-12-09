package com.flipperdevices.scenekit.core.model

public data class FrameStats(
    val windowMillis: Float,
    val framesRendered: Int,
    val framesDropped: Int,
    val framesCapped: Int,
    val missedVsyncs: Int,
    val averageFps: Float,
    val frameTimeP50Millis: Float,
    val frameTimeP95Millis: Float,
    val frameTimeMaxMillis: Float,
    val mainThreadAverageMillis: Float,
    val mainThreadMaxMillis: Float,
    val resolutionScale: Float?,
    val gpuFrameMillis: Float?,
)

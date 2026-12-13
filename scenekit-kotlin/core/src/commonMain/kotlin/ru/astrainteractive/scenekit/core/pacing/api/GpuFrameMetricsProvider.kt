package ru.astrainteractive.scenekit.core.pacing.api

import kotlin.time.Duration

internal interface GpuFrameMetricsProvider {
    fun readResolutionScale(): Float?

    fun readGpuFrameDuration(): Duration?
}

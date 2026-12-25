package ru.astrainteractive.scenekit.sample.compose.shared.meadow.memory

import kotlinx.coroutines.awaitCancellation
import kotlin.time.Duration
import kotlin.time.TimeMark
import kotlin.time.TimeSource

internal class MeadowClock(private val timeSource: TimeSource) {
    private var finishedTime = Duration.ZERO
    private var startMark: TimeMark? = null
    private var trackerCount = 0

    fun computePlayedTime(): Duration = finishedTime + (startMark?.elapsedNow() ?: Duration.ZERO)

    suspend fun trackPlaying() {
        if (trackerCount == 0) startMark = timeSource.markNow()
        trackerCount++
        try {
            awaitCancellation()
        } finally {
            trackerCount--
            if (trackerCount == 0) {
                finishedTime = computePlayedTime()
                startMark = null
            }
        }
    }
}

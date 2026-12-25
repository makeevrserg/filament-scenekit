package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import androidx.compose.ui.geometry.Offset
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowBigCloud
import kotlin.time.Duration
import kotlin.time.DurationUnit

internal const val BIG_CLOUD_SPAN = 3020f

internal fun MeadowBigCloud.isHit(point: Offset, playedTime: Duration): Boolean {
    val travel = speed * playedTime.toDouble(DurationUnit.SECONDS).toFloat()
    val centerX = (homeX + travel + BIG_CLOUD_SPAN / 2f).mod(BIG_CLOUD_SPAN) - BIG_CLOUD_SPAN / 2f
    val distance = Offset(x = (point.x - centerX) / halfWidth, y = (point.y - centerY) / halfHeight)
    return distance.getDistanceSquared() <= 1f
}

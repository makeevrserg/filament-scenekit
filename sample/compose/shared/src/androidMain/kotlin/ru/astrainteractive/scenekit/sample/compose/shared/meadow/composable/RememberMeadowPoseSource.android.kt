package ru.astrainteractive.scenekit.sample.compose.shared.meadow.composable

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalView
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.api.MeadowPoseSource
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.sensor.SensorMeadowPoseSource

@Composable
internal actual fun rememberMeadowPoseSource(): MeadowPoseSource {
    val view = LocalView.current
    return remember(view) { SensorMeadowPoseSource(view) }
}

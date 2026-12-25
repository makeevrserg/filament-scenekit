package ru.astrainteractive.scenekit.sample.compose.shared.meadow.composable

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.api.MeadowPoseSource
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.stub.NoOpMeadowPoseSource

@Composable
internal actual fun rememberMeadowPoseSource(): MeadowPoseSource {
    return remember { NoOpMeadowPoseSource }
}

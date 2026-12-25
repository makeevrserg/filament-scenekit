package ru.astrainteractive.scenekit.sample.compose.shared.meadow.stub

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.emptyFlow
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.api.MeadowPoseSource
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPose

internal object NoOpMeadowPoseSource : MeadowPoseSource {
    override val poses: Flow<MeadowPose> = emptyFlow()
}

package ru.astrainteractive.scenekit.sample.compose.shared.meadow.api

import kotlinx.coroutines.flow.Flow
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPose

internal interface MeadowPoseSource {
    val poses: Flow<MeadowPose>
}

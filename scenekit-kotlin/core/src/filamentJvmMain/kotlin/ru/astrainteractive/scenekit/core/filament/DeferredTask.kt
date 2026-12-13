package ru.astrainteractive.scenekit.core.filament

import ru.astrainteractive.scenekit.core.material.model.MeshKind
import sceneapi.v1.LSystemDesc

internal sealed interface DeferredTask {
    data class WarmMaterial(
        val id: String,
        val kind: MeshKind,
    ) : DeferredTask

    data class WarmImages(val id: String) : DeferredTask

    data class WarmLsystem(val recipe: LSystemDesc) : DeferredTask

    data class BuildMesh(val node: Int) : DeferredTask

    data class BuildModule(
        val generator: Int,
        val slot: Int,
    ) : DeferredTask

    data class BuildLsystem(val mesh: GeneratedMesh) : DeferredTask
}

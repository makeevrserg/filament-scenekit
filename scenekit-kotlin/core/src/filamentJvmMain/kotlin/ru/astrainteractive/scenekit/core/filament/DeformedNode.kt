package ru.astrainteractive.scenekit.core.filament

internal class DeformedNode(
    val node: Int,
    val uid: String,
    val parts: List<GeometryPart>,
) {
    var revision: Long = ModuleInstances.UNSET_REVISION
        private set

    fun updateRevision(value: Long) {
        revision = value
    }
}

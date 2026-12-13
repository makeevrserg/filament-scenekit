package ru.astrainteractive.scenekit.core.filament

internal class MeshNode(
    val node: Int,
    val entity: Int,
) {
    var isInScene: Boolean = false
        private set

    fun updateInScene(shown: Boolean) {
        isInScene = shown
    }
}

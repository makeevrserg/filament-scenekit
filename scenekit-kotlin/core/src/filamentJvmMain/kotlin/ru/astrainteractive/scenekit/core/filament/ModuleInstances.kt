package ru.astrainteractive.scenekit.core.filament

internal class ModuleInstances(
    val count: Int,
    val datablock: Int?,
    val motionWidth: Int,
) {
    var chunks: List<ModuleChunk>? = null
    var revision: Long = UNSET_REVISION
    var tableRevision: Long = UNSET_REVISION
    var isCollapsed: Boolean = false

    companion object {
        const val UNSET_REVISION: Long = -1L
    }
}

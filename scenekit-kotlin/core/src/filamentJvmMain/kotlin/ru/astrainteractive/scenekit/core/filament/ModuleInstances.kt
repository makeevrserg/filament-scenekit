package ru.astrainteractive.scenekit.core.filament

internal class ModuleInstances(
    count: Int,
    val capacity: Int,
    val datablock: Int?,
    val motionWidth: Int,
) {
    var count: Int = count
        private set
    var chunks: List<ModuleChunk>? = null
        private set
    var revision: Long = UNSET_REVISION
        private set
    var tableRevision: Long = UNSET_REVISION
        private set
    var isCollapsed: Boolean = false
        private set

    fun updateCount(value: Int) {
        count = value
    }

    fun attachChunks(built: List<ModuleChunk>) {
        chunks = built
        tableRevision = UNSET_REVISION
    }

    fun updateRevision(value: Long) {
        revision = value
    }

    fun updateTableRevision(value: Long) {
        tableRevision = value
    }

    fun updateCollapsed(collapsed: Boolean) {
        isCollapsed = collapsed
    }

    companion object {
        const val UNSET_REVISION: Long = -1L
    }
}

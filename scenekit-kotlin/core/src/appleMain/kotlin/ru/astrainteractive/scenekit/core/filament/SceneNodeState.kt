package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFEngine
import cnames.structs.SKFStage
import kotlinx.cinterop.ByteVar
import kotlinx.cinterop.CPointer
import kotlinx.cinterop.FloatVar
import kotlinx.cinterop.plus
import kotlinx.cinterop.reinterpret
import kotlinx.cinterop.toCPointer
import okio.ByteString
import ru.astrainteractive.scenekit.filamentapple.skf_stage_add
import ru.astrainteractive.scenekit.filamentapple.skf_stage_remove
import ru.astrainteractive.scenekit.filamentapple.skf_transform_set
import sceneapi.v1.Span
import uniffi.sk_ffi.FrameView

internal class SceneNodeState(
    private val engine: CPointer<SKFEngine>,
    private val stage: CPointer<SKFStage>,
    nodeCount: Int,
) {
    private var dataBase: CPointer<ByteVar>? = null
    private var dataLength: Int = 0
    private var visible: ByteString = ByteString.EMPTY

    val nodeChanged: BooleanArray = BooleanArray(nodeCount)

    fun readData(view: FrameView) {
        dataBase = view.dataAddress.toLong().toCPointer()
        dataLength = view.dataLength.toInt()
    }

    fun readVisibility(flags: ByteString): Boolean {
        if (visible == flags) return false
        visible = flags
        return true
    }

    fun isVisible(node: Int): Boolean = node in 0 until visible.size && visible[node].toInt() != 0

    fun markChangedNodes(changedNodes: List<Int>, isFull: Boolean) {
        nodeChanged.fill(isFull)
        changedNodes.filter { node -> node in nodeChanged.indices }.forEach { node -> nodeChanged[node] = true }
    }

    fun findWorld(worlds: Span?, node: Int): CPointer<FloatVar>? {
        val span = worlds ?: return null
        val base = dataBase ?: return null
        val count = minOf(span.length, dataLength - span.offset) / MATRIX_BYTES
        if (node !in 0 until count) return null
        val byteOffset = span.offset + node * MATRIX_BYTES
        val address = base + byteOffset.toLong()
        return address?.reinterpret()
    }

    fun applyWorld(worlds: Span?, entity: UInt, node: Int) {
        findWorld(worlds, node)?.let { matrix ->
            skf_transform_set(
                engine,
                entity,
                matrix,
            )
        }
    }

    fun toggle(entity: UInt, current: Boolean, show: Boolean): Boolean {
        if (show == current) return current
        if (show) skf_stage_add(stage, entity) else skf_stage_remove(stage, entity)
        return show
    }

    fun interface Factory {
        operator fun invoke(
            engine: CPointer<SKFEngine>,
            stage: CPointer<SKFStage>,
            nodeCount: Int,
        ): SceneNodeState
    }

    private companion object {
        const val MATRIX_BYTES = 16 * Float.SIZE_BYTES
    }
}

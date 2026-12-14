package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine
import com.google.android.filament.Scene
import okio.ByteString
import ru.astrainteractive.scenekit.core.pacing.memory.RenderBench
import ru.astrainteractive.scenekit.core.util.sliceRegion
import sceneapi.v1.Span
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.FloatBuffer

internal class SceneNodeState(
    engine: Engine,
    private val scene: Scene,
    private val bench: RenderBench,
    nodeCount: Int,
) {
    private val transforms = engine.transformManager
    private var visible = ByteArray(0)
    private var nodeWorlds: FloatBuffer = FloatBuffer.allocate(0)

    val matrix: FloatArray = FloatArray(MATRIX_SIZE)
    val nodeChanged: BooleanArray = BooleanArray(nodeCount)

    fun isVisibleIn(flags: ByteArray, node: Int): Boolean = node < flags.size && flags[node].toInt() != 0

    fun isVisible(node: Int): Boolean = isVisibleIn(visible, node)

    fun readVisibility(flags: ByteString): Boolean {
        if (visible.size == flags.size && flags.rangeEquals(0, visible, 0, flags.size)) return false
        if (visible.size != flags.size) visible = ByteArray(flags.size)
        flags.copyInto(
            0,
            visible,
            0,
            flags.size,
        )
        return true
    }

    fun updateNodeWorlds(data: ByteBuffer, span: Span?) {
        nodeWorlds = if (span == null) {
            FloatBuffer.allocate(0)
        } else {
            data
                .sliceRegion(span.offset, span.length)
                .order(ByteOrder.LITTLE_ENDIAN)
                .asFloatBuffer()
        }
    }

    fun markChangedNodes(changedNodes: List<Int>, isFull: Boolean) {
        nodeChanged.fill(isFull)
        changedNodes.forEach { node -> if (node < nodeChanged.size) nodeChanged[node] = true }
    }

    fun readWorld(node: Int): Boolean {
        val worlds = nodeWorlds
        if (node < 0 || (node + 1) * MATRIX_SIZE > worlds.limit()) return false
        worlds.position(node * MATRIX_SIZE)
        worlds.get(matrix)
        return true
    }

    fun setWorld(entity: Int, node: Int) {
        if (!readWorld(node)) return
        transforms.setTransform(transforms.getInstance(entity), matrix)
        bench.recordTransform()
    }

    fun isCollapsed(node: Int): Boolean {
        if (!readWorld(node)) return false
        for (column in 0 until BASIS_COLUMNS) {
            val start = column * BASIS_COLUMNS_STRIDE
            val x = matrix[start]
            val y = matrix[start + 1]
            val z = matrix[start + 2]
            if (x * x + y * y + z * z != 0f) return false
        }
        return true
    }

    fun toggleEntity(
        entity: Int,
        isCurrentlyShown: Boolean,
        shouldShow: Boolean,
    ): Boolean {
        if (shouldShow == isCurrentlyShown) return isCurrentlyShown
        if (shouldShow) scene.addEntity(entity) else scene.remove(entity)
        return shouldShow
    }

    companion object {
        const val MATRIX_SIZE: Int = 16
        private const val BASIS_COLUMNS = 3
        private const val BASIS_COLUMNS_STRIDE = 4
    }
}

package ru.astrainteractive.scenekit.core.util

import ru.astrainteractive.scenekit.core.geometry.model.MeshStreams
import ru.astrainteractive.scenekit.core.geometry.model.PreparedPart
import ru.astrainteractive.scenekit.core.geometry.model.VertexLayout

private const val MAGIC = 0x314D_4B53
private const val VERSION = 1
private const val HEADER_SIZE = 88
private const val VERSION_OFFSET = 4
private const val VERTEX_COUNT_OFFSET = 8
private const val FLAGS_OFFSET = 12
private const val BOUNDS_OFFSET = 16
private const val SECTION_TABLE_OFFSET = 40
private const val SECTION_ENTRY_SIZE = 8
private const val SECTION_LENGTH_OFFSET = 4
private const val ORIENT_UVS_FLAG = 1
private const val POSITION_SECTION = 0
private const val NORMAL_SECTION = 1
private const val UV_SECTION = 2
private const val TANGENT_SECTION = 3
private const val COLOR_SECTION = 4
private const val INDEX_SECTION = 5

private fun isValid(blob: ByteArray): Boolean {
    if (blob.size < HEADER_SIZE) return false
    val hasMagic = blob.readIntLe(0) == MAGIC
    return hasMagic && blob.readIntLe(VERSION_OFFSET) == VERSION
}

private fun findSection(blob: ByteArray, index: Int): ByteArray? {
    val entry = SECTION_TABLE_OFFSET + index * SECTION_ENTRY_SIZE
    val length = blob.readIntLe(entry + SECTION_LENGTH_OFFSET)
    if (length == 0) return null
    return blob.region(blob.readIntLe(entry), length)
}

internal fun buildBakedPart(blob: ByteArray?, material: String?): PreparedPart? {
    val valid = blob?.takeIf(::isValid) ?: return null
    val count = valid.readIntLe(VERTEX_COUNT_OFFSET)
    if (count <= 0) return null
    val indexBytes = findSection(valid, INDEX_SECTION)?.takeIf(ByteArray::isNotEmpty) ?: return null
    val positionBytes = findSection(valid, POSITION_SECTION) ?: return null
    val uvBytes = findSection(valid, UV_SECTION) ?: return null
    val colors = findSection(valid, COLOR_SECTION) ?: return null
    val uvs = uvBytes.toFloatArray()
    val orientsUvs = valid.readIntLe(FLAGS_OFFSET) and ORIENT_UVS_FLAG != 0
    val streams = MeshStreams(
        positions = positionBytes.toFloatArray(),
        normals = findSection(valid, NORMAL_SECTION)?.toFloatArray() ?: FloatArray(0),
        uvs = if (orientsUvs) uvs else FloatArray(0),
        colors = FloatArray(0),
        tangents = findSection(valid, TANGENT_SECTION)?.toFloatArray() ?: FloatArray(0),
        indices = indexBytes.toIntArray(),
    )
    val hasPositions = streams.positions.size == count * VertexLayout.POSITION_COMPONENTS
    val hasUvs = uvs.size >= count * VertexLayout.UV_COMPONENTS
    val hasColors = colors.size >= count * VertexLayout.COLOR_COMPONENTS
    if (!hasPositions || !hasUvs || !hasColors) return null
    val bounds = List(VertexLayout.BOUNDS_COMPONENTS) { index ->
        valid.readFloatLe(BOUNDS_OFFSET + index * Float.SIZE_BYTES)
    }
    return PreparedPart(
        count = count,
        positions = positionBytes,
        quats = streams.computeOrientation(),
        colors = colors,
        uvs = uvBytes,
        indices = streams.indices,
        box = computeBox(bounds),
        materialId = material,
    )
}

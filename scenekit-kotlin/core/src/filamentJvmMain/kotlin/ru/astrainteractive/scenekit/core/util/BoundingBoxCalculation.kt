package ru.astrainteractive.scenekit.core.util

import com.google.android.filament.Box

private fun isValidBox(box: Box): Boolean {
    val cx = box.centerX
    val cy = box.centerY
    val cz = box.centerZ
    val hx = box.halfExtentX
    val hy = box.halfExtentY
    val hz = box.halfExtentZ
    val areValuesFinite = cx.isFinite() &&
        cy.isFinite() &&
        cz.isFinite() &&
        hx.isFinite() &&
        hy.isFinite() &&
        hz.isFinite()
    val areExtentsNonNegative = hx >= 0f && hy >= 0f && hz >= 0f
    return areValuesFinite && areExtentsNonNegative
}

internal fun computeUnionBoundingBox(boxes: List<Box>): Box? {
    if (boxes.isEmpty()) return null
    var minX = Float.POSITIVE_INFINITY
    var minY = Float.POSITIVE_INFINITY
    var minZ = Float.POSITIVE_INFINITY
    var maxX = Float.NEGATIVE_INFINITY
    var maxY = Float.NEGATIVE_INFINITY
    var maxZ = Float.NEGATIVE_INFINITY
    for (box in boxes) {
        if (!isValidBox(box)) return null
        minX = minOf(minX, box.centerX - box.halfExtentX)
        minY = minOf(minY, box.centerY - box.halfExtentY)
        minZ = minOf(minZ, box.centerZ - box.halfExtentZ)
        maxX = maxOf(maxX, box.centerX + box.halfExtentX)
        maxY = maxOf(maxY, box.centerY + box.halfExtentY)
        maxZ = maxOf(maxZ, box.centerZ + box.halfExtentZ)
    }
    val cx = (minX + maxX) * 0.5f
    val cy = (minY + maxY) * 0.5f
    val cz = (minZ + maxZ) * 0.5f
    val hx = (maxX - minX) * 0.5f
    val hy = (maxY - minY) * 0.5f
    val hz = (maxZ - minZ) * 0.5f
    val areResultValuesFinite = cx.isFinite() &&
        cy.isFinite() &&
        cz.isFinite() &&
        hx.isFinite() &&
        hy.isFinite() &&
        hz.isFinite()
    if (!areResultValuesFinite || maxOf(hx, hy, hz) <= 0f) return null
    return Box(cx, cy, cz, hx, hy, hz)
}

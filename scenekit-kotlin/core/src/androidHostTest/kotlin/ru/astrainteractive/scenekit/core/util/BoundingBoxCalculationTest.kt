@file:Suppress("FunctionNaming")

package ru.astrainteractive.scenekit.core.util

import com.google.android.filament.Box
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertNull

class BoundingBoxCalculationTest {
    @Test
    fun GIVEN_empty_boxes_WHEN_computing_union_THEN_returns_null() {
        assertNull(computeUnionBoundingBox(emptyList()))
    }

    @Test
    fun GIVEN_multiple_valid_boxes_WHEN_computing_union_THEN_encloses_all_parts() {
        val first = Box(0f, 0f, 0f, 1f, 2f, 3f)
        val second = Box(4f, -2f, 1f, 2f, 1f, 1f)

        val union = assertNotNull(computeUnionBoundingBox(listOf(first, second)))

        assertEquals(2.5f, union.centerX, absoluteTolerance = 1e-5f)
        assertEquals(-0.5f, union.centerY, absoluteTolerance = 1e-5f)
        assertEquals(0f, union.centerZ, absoluteTolerance = 1e-5f)
        assertEquals(3.5f, union.halfExtentX, absoluteTolerance = 1e-5f)
        assertEquals(2.5f, union.halfExtentY, absoluteTolerance = 1e-5f)
        assertEquals(3f, union.halfExtentZ, absoluteTolerance = 1e-5f)
    }

    @Test
    fun GIVEN_box_with_non_finite_or_negative_extent_WHEN_computing_union_THEN_returns_null() {
        val valid = Box(0f, 0f, 0f, 1f, 1f, 1f)
        assertNull(computeUnionBoundingBox(listOf(valid, Box(Float.NaN, 0f, 0f, 1f, 1f, 1f))))
        assertNull(computeUnionBoundingBox(listOf(valid, Box(0f, 0f, 0f, Float.POSITIVE_INFINITY, 1f, 1f))))
        assertNull(computeUnionBoundingBox(listOf(valid, Box(0f, 0f, 0f, -0.5f, 1f, 1f))))
    }

    @Test
    fun GIVEN_zero_volume_degenerate_box_WHEN_computing_union_THEN_returns_null() {
        assertNull(computeUnionBoundingBox(listOf(Box(1f, 2f, 3f, 0f, 0f, 0f))))
    }

    @Test
    fun GIVEN_flat_quad_with_one_zero_axis_WHEN_computing_union_THEN_returns_valid_box() {
        val flatQuad = Box(0f, 1f, 2f, 2f, 3f, 0f)

        val union = assertNotNull(computeUnionBoundingBox(listOf(flatQuad)))

        assertEquals(2f, union.halfExtentX, absoluteTolerance = 1e-5f)
        assertEquals(3f, union.halfExtentY, absoluteTolerance = 1e-5f)
        assertEquals(0f, union.halfExtentZ, absoluteTolerance = 1e-5f)
    }
}

@file:Suppress("FunctionNaming")

package ru.astrainteractive.scenekit.core.util

import ru.astrainteractive.scenekit.core.model.CenteredViewportRect
import kotlin.test.Test
import kotlin.test.assertEquals

class ViewportCropCalculationTest {
    @Test
    fun GIVEN_zero_crop_WHEN_computing_centered_viewport_THEN_returns_full_surface() {
        val result = computeCenteredViewport(
            surfaceWidth = 1080,
            surfaceHeight = 2400,
            cropWidth = 0,
            cropHeight = 0,
        )

        assertEquals(
            CenteredViewportRect(
                left = 0,
                bottom = 0,
                width = 1080,
                height = 2400,
            ),
            result,
        )
    }

    @Test
    fun GIVEN_even_crop_smaller_than_surface_WHEN_computing_centered_viewport_THEN_centers_symmetrically() {
        val result = computeCenteredViewport(
            surfaceWidth = 1080,
            surfaceHeight = 2400,
            cropWidth = 976,
            cropHeight = 1320,
        )

        assertEquals(
            CenteredViewportRect(
                left = 52,
                bottom = 540,
                width = 976,
                height = 1320,
            ),
            result,
        )
    }

    @Test
    fun GIVEN_mismatched_parity_crop_WHEN_computing_centered_viewport_THEN_aligns_parity_for_exact_center() {
        val evenSurface = computeCenteredViewport(
            surfaceWidth = 1080,
            surfaceHeight = 2400,
            cropWidth = 975,
            cropHeight = 1319,
        )
        assertEquals(
            CenteredViewportRect(
                left = 52,
                bottom = 540,
                width = 976,
                height = 1320,
            ),
            evenSurface,
        )
        assertEquals(1080, evenSurface.left * 2 + evenSurface.width)
        assertEquals(2400, evenSurface.bottom * 2 + evenSurface.height)

        val oddSurface = computeCenteredViewport(
            surfaceWidth = 1081,
            surfaceHeight = 2401,
            cropWidth = 976,
            cropHeight = 1320,
        )
        assertEquals(
            CenteredViewportRect(
                left = 52,
                bottom = 540,
                width = 977,
                height = 1321,
            ),
            oddSurface,
        )
        assertEquals(1081, oddSurface.left * 2 + oddSurface.width)
        assertEquals(2401, oddSurface.bottom * 2 + oddSurface.height)
    }

    @Test
    fun GIVEN_crop_larger_than_surface_WHEN_computing_centered_viewport_THEN_clamps_to_full_surface() {
        val result = computeCenteredViewport(
            surfaceWidth = 1080,
            surfaceHeight = 2400,
            cropWidth = 1500,
            cropHeight = 3000,
        )

        assertEquals(
            CenteredViewportRect(
                left = 0,
                bottom = 0,
                width = 1080,
                height = 2400,
            ),
            result,
        )
    }
}

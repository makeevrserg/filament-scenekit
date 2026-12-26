package ru.astrainteractive.scenekit.compose.scene.shared.util

import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Outline
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection

internal class RoundedRectClipShape(
    private val rect: Rect,
    private val cornerRadiusPx: Float,
) : Shape {
    override fun createOutline(
        size: Size,
        layoutDirection: LayoutDirection,
        density: Density,
    ): Outline {
        val clampedRadius = cornerRadiusPx.coerceAtLeast(0f)
        return Outline.Rounded(
            RoundRect(
                left = rect.left,
                top = rect.top,
                right = rect.right.coerceAtLeast(rect.left),
                bottom = rect.bottom.coerceAtLeast(rect.top),
                cornerRadius = CornerRadius(clampedRadius, clampedRadius),
            ),
        )
    }

    override fun equals(other: Any?): Boolean {
        if (this === other) return true
        if (other !is RoundedRectClipShape) return false
        return rect == other.rect && cornerRadiusPx == other.cornerRadiusPx
    }

    override fun hashCode(): Int = 31 * rect.hashCode() + cornerRadiusPx.hashCode()
}

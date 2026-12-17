package ru.astrainteractive.scenekit.appleui.view

import kotlinx.cinterop.readValue
import platform.AppKit.NSView
import platform.CoreGraphics.CGRectZero
import platform.Foundation.NSSelectorFromString
import platform.QuartzCore.CADisplayLink
import platform.QuartzCore.CALayer
import platform.QuartzCore.CAMetalLayer
import ru.astrainteractive.scenekit.appleui.displaylink.FRAME_TARGET_STEP_SELECTOR
import ru.astrainteractive.scenekit.appleui.displaylink.FrameTarget

private const val FALLBACK_SCALE = 2.0

internal class MetalHostView(
    private val metalLayer: CAMetalLayer,
    frameTargetFactory: FrameTarget.Factory,
) : NSView(frame = CGRectZero.readValue()) {
    val frameTarget: FrameTarget = frameTargetFactory.invoke(metalLayer)

    var pixelScale: Double? = null
        set(value) {
            if (field == value) return
            field = value
            needsLayout = true
        }

    override fun makeBackingLayer(): CALayer = metalLayer

    override fun viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        if (window == null) {
            frameTarget.attach(null)
            return
        }
        // AppKit's Kotlin/Native binding types this as the forward declaration objcnames.classes.CADisplayLink.
        val link: Any = displayLinkWithTarget(frameTarget, NSSelectorFromString(FRAME_TARGET_STEP_SELECTOR))
        frameTarget.attach(link as CADisplayLink)
    }

    override fun layout() {
        super.layout()
        frameTarget.resize(bounds, pixelScale ?: window?.backingScaleFactor ?: FALLBACK_SCALE)
    }

    init {
        wantsLayer = true
        metalLayer.opaque = true
    }
}

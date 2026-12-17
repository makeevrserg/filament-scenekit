package ru.astrainteractive.scenekit.appleui.displaylink

import kotlinx.cinterop.CValue
import kotlinx.cinterop.ObjCAction
import platform.CoreGraphics.CGRect
import platform.CoreGraphics.CGRectGetHeight
import platform.CoreGraphics.CGRectGetWidth
import platform.CoreGraphics.CGSizeMake
import platform.Foundation.NSRunLoop
import platform.Foundation.NSRunLoopCommonModes
import platform.QuartzCore.CADisplayLink
import platform.QuartzCore.CAMetalLayer
import platform.darwin.NSObject

internal const val FRAME_TARGET_STEP_SELECTOR = "step:"

internal class FrameTarget(private val layer: CAMetalLayer) : NSObject() {
    private var link: CADisplayLink? = null
    private var drawableWidth: Int = 0
    private var drawableHeight: Int = 0

    var isVisible: Boolean = true
        set(value) {
            field = value
            updatePlayback()
        }

    private fun updatePlayback() {
        val currentLink = link ?: return
        currentLink.paused = !isVisible || drawableWidth <= 0 || drawableHeight <= 0
    }

    fun attach(newLink: CADisplayLink?) {
        link?.invalidate()
        link = newLink
        updatePlayback()
        newLink?.addToRunLoop(NSRunLoop.currentRunLoop, NSRunLoopCommonModes)
    }

    fun resize(bounds: CValue<CGRect>, scale: Double) {
        drawableWidth = CGRectGetWidth(bounds).times(scale).toInt()
        drawableHeight = CGRectGetHeight(bounds).times(scale).toInt()
        layer.contentsScale = scale
        layer.drawableSize = CGSizeMake(drawableWidth.toDouble(), drawableHeight.toDouble())
        updatePlayback()
    }

    @ObjCAction
    fun step(link: CADisplayLink) {
    }
}

package ru.astrainteractive.scenekit.appleui.view

import kotlinx.cinterop.ObjCClass
import kotlinx.cinterop.readValue
import platform.CoreGraphics.CGRectZero
import platform.Foundation.NSSelectorFromString
import platform.QuartzCore.CADisplayLink
import platform.QuartzCore.CAMetalLayer
import platform.UIKit.UIScreen
import platform.UIKit.UIView
import platform.UIKit.UIViewMeta
import ru.astrainteractive.scenekit.appleui.displaylink.FrameTarget

internal class MetalHostView(frameTargetFactory: FrameTarget.Factory) : UIView(frame = CGRectZero.readValue()) {
    val frameTarget: FrameTarget = frameTargetFactory.invoke(layer as CAMetalLayer)

    var pixelScale: Double? = null
        set(value) {
            if (field == value) return
            field = value
            setNeedsLayout()
        }

    override fun didMoveToWindow() {
        super.didMoveToWindow()
        val selector = NSSelectorFromString(FrameTarget.Selectors.STEP)
        val link = if (window == null) null else CADisplayLink.displayLinkWithTarget(frameTarget, selector)
        frameTarget.attach(link)
    }

    override fun layoutSubviews() {
        super.layoutSubviews()
        frameTarget.resize(bounds, pixelScale ?: window?.screen?.scale ?: UIScreen.mainScreen.scale)
    }

    init {
        layer.opaque = true
    }

    companion object : UIViewMeta() {
        override fun layerClass(): ObjCClass = CAMetalLayer
    }
}

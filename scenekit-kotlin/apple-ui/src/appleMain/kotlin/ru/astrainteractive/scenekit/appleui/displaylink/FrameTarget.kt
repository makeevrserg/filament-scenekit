package ru.astrainteractive.scenekit.appleui.displaylink

import kotlinx.cinterop.CValue
import kotlinx.cinterop.ObjCAction
import platform.CoreGraphics.CGRect
import platform.CoreGraphics.CGRectGetHeight
import platform.CoreGraphics.CGRectGetWidth
import platform.QuartzCore.CADisplayLink
import platform.QuartzCore.CAMetalLayer
import platform.darwin.NSObject
import ru.astrainteractive.scenekit.core.filament.MetalSceneTarget
import ru.astrainteractive.scenekit.core.filament.SceneKitScene

internal const val FRAME_TARGET_STEP_SELECTOR = "step:"

internal class FrameTarget(private val layer: CAMetalLayer) : NSObject() {
    private val target: MetalSceneTarget = MetalSceneTarget(layer)
    private var scene: SceneKitScene? = null

    var isVisible: Boolean = true
        set(value) {
            field = value
            target.updateVisibility(value)
        }

    fun attach(newLink: CADisplayLink?) {
        target.attach(newLink)
    }

    fun resize(bounds: CValue<CGRect>, scale: Double) {
        layer.contentsScale = scale
        target.resize(CGRectGetWidth(bounds).times(scale).toInt(), CGRectGetHeight(bounds).times(scale).toInt())
    }

    fun load(path: String) {
        scene?.close()
        val loaded = SceneKitScene(path)
        scene = loaded
        target.show(loaded)
        loaded.play()
    }

    fun play() {
        scene?.play()
    }

    fun pause() {
        scene?.pause()
    }

    @ObjCAction
    fun step(link: CADisplayLink) {
        target.step(link.targetTimestamp)
    }
}

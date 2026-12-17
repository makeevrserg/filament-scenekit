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
import kotlin.time.Duration.Companion.seconds

internal class FrameTarget(
    private val layer: CAMetalLayer,
    private val target: MetalSceneTarget,
    private val sceneFactory: SceneKitScene.Factory,
) : NSObject() {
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
        val width = CGRectGetWidth(bounds).times(scale).toInt()
        val height = CGRectGetHeight(bounds).times(scale).toInt()
        target.resize(width, height)
    }

    fun load(path: String) {
        scene?.close()
        val loaded = sceneFactory.invoke(path)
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
        target.step(link.targetTimestamp.seconds)
    }

    fun interface Factory {
        operator fun invoke(layer: CAMetalLayer): FrameTarget
    }

    object Selectors {
        const val STEP = "step:"
    }
}

package ru.astrainteractive.scenekit.godot.jni

import kotlinx.coroutines.runBlocking
import okio.FileSystem
import okio.Path.Companion.toPath
import ru.astrainteractive.scenekit.core.filament.SceneKitRuntime
import ru.astrainteractive.scenekit.core.filament.SteppedScene
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.geometry.model.ViewCamera
import ru.astrainteractive.scenekit.core.model.BindingValue
import ru.astrainteractive.scenekit.godot.di.EmbeddedSceneModule
import java.nio.ByteBuffer

internal class EmbeddedScene private constructor(
    private val runtime: SceneKitRuntime,
    private val scene: SteppedScene,
) {
    fun setBoolean(name: String, value: Boolean) {
        runBlocking { scene.setBinding(name, BindingValue.Bool(value)) }
    }

    fun setNumber(name: String, value: Double) {
        runBlocking { scene.setBinding(name, BindingValue.Number(value)) }
    }

    fun setText(name: String, value: String) {
        runBlocking { scene.setBinding(name, BindingValue.Text(value)) }
    }

    fun fireTrigger(name: String) {
        runBlocking { scene.fire(name) }
    }

    fun setCamera(
        model: FloatArray,
        projection: DoubleArray,
        near: Double,
        far: Double,
    ) {
        val camera = ViewCamera(
            model = model,
            projection = projection,
            near = near,
            far = far,
        )
        runBlocking { scene.setViewCamera(camera) }
    }

    fun step(seconds: Float) {
        runBlocking { scene.step(seconds) }
    }

    fun render(
        width: Int,
        height: Int,
        pixels: ByteBuffer,
    ) {
        runBlocking {
            scene.render(
                width = width,
                height = height,
                pixels = pixels,
            )
        }
    }

    fun close() {
        runBlocking {
            try {
                scene.close()
            } finally {
                runtime.shutDown()
            }
        }
    }

    companion object {
        const val INTERFACE_VERSION: Int = 1

        @JvmStatic
        fun open(folder: String): EmbeddedScene {
            val runtime = EmbeddedSceneModule().runtime
            return runBlocking {
                try {
                    val scene = runtime.openSteppedScene(SceneFolder(FileSystem.SYSTEM, folder.toPath()))
                    EmbeddedScene(runtime, scene)
                } catch (t: Throwable) {
                    runtime.shutDown()
                    throw t
                }
            }
        }
    }
}

package ru.astrainteractive.scenekit.core.filament

import okio.FileSystem
import okio.IOException
import okio.Path.Companion.toPath
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.model.SceneError
import uniffi.sk_ffi.SkException

public class SceneKitScene(path: String) {
    internal var core: SceneCore? = null
        private set

    public fun play() {
        RenderLane.post { core?.isPlaying = true }
    }

    public fun pause() {
        RenderLane.post { core?.isPlaying = false }
    }

    public fun reset() {
        RenderLane.post { core?.reset() }
    }

    public fun close() {
        RenderLane.post {
            core?.close()
            core = null
        }
    }

    init {
        RenderLane.post { core = load(path) }
    }

    private companion object {
        fun load(path: String): SceneCore? {
            return try {
                SceneCore(SceneFolder(FileSystem.SYSTEM, path.toPath()))
            } catch (exception: SceneError) {
                logScene("scene $path failed to load: ${exception.message}")
                null
            } catch (exception: SkException) {
                logScene("scene $path failed to load: ${exception.message}")
                null
            } catch (exception: IOException) {
                logScene("scene $path failed to load: ${exception.message}")
                null
            }
        }
    }
}

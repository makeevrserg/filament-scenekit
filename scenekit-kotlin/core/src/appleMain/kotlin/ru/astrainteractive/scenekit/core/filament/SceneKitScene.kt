package ru.astrainteractive.scenekit.core.filament

import ru.astrainteractive.scenekit.core.annotation.SceneKitPlatformApi

@SceneKitPlatformApi
public class SceneKitScene internal constructor(
    path: String,
    private val lane: RenderLane,
    private val coreFactory: SceneCore.Factory,
) {
    internal var core: SceneCore? = null
        private set

    private fun load(path: String): SceneCore? {
        return coreFactory.invoke(path).getOrElse { t ->
            logScene("scene $path failed to load: ${t.message}")
            null
        }
    }

    public fun play() {
        lane.post { core?.isPlaying = true }
    }

    public fun pause() {
        lane.post { core?.isPlaying = false }
    }

    public fun reset() {
        lane.post { core?.reset() }
    }

    public fun close() {
        lane.post {
            core?.close()
            core = null
        }
    }

    init {
        lane.post { core = load(path) }
    }

    public fun interface Factory {
        public operator fun invoke(path: String): SceneKitScene
    }
}

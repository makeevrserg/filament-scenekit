package ru.astrainteractive.scenekit.sample.compose.shared.scene.feature

import com.arkivanov.essenty.instancekeeper.InstanceKeeper
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import okio.FileSystem
import okio.Path.Companion.toPath
import ru.astrainteractive.scenekit.core.filament.SceneKitRuntime
import ru.astrainteractive.scenekit.core.filament.SceneKitScene
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.memory.MeadowMemory
import ru.astrainteractive.scenekit.sample.compose.shared.scene.api.SceneControlsRepository
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SceneControls
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SceneState
import ru.astrainteractive.scenekit.sample.compose.shared.scene.util.resolveBundlePath
import ru.astrainteractive.scenekit.sample.compose.shared.scene.util.toRenderSettings
import kotlin.coroutines.cancellation.CancellationException

internal class SceneFeature(
    sampleScene: SampleScene,
    runtime: SceneKitRuntime,
    fileSystem: FileSystem,
    controlsRepository: SceneControlsRepository,
    private val logger: SceneLogger
) : InstanceKeeper.Instance {
    private val mainCoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val controls = controlsRepository.observeControls(sampleScene)
    private val mutableState = MutableStateFlow(
        SceneState(
            controls = controls.value,
            scene = null,
            meadowMemory = MeadowMemory(),
            isFrameShown = false,
            isFailed = false
        )
    )
    val state: StateFlow<SceneState> = mutableState.asStateFlow()

    private fun applyControls(scene: SceneKitScene, controls: SceneControls) {
        scene.setRenderSettings(controls.quality.toRenderSettings())
        scene.setPlaying(controls.isPlaying)
    }

    private fun reportFailure(t: Throwable) {
        logger.error(
            LOG_TAG,
            "Scene load failed",
            t
        )
        mutableState.update { current -> current.copy(isFailed = true) }
    }

    override fun onDestroy() {
        mainCoroutineScope.cancel()
        mutableState.value.scene?.close()
    }

    init {
        controls
            .onEach { next ->
                val previous = mutableState.value
                val isRestarted = next.restartCount != previous.controls.restartCount
                previous.scene?.let { scene ->
                    applyControls(scene, next)
                    if (isRestarted) scene.reset()
                }
                val meadowMemory = if (isRestarted) MeadowMemory() else previous.meadowMemory
                mutableState.update { current ->
                    current.copy(
                        controls = next,
                        meadowMemory = meadowMemory
                    )
                }
            }
            .launchIn(mainCoroutineScope)
    }

    init {
        mainCoroutineScope.launch {
            val scene = runCatching {
                val bundlePath = sampleScene.resolveBundlePath().toPath()
                runtime.openScene(SceneFolder(fileSystem, bundlePath))
            }
                .onFailure { t -> if (t is CancellationException) throw t }
                .onFailure(::reportFailure)
                .getOrNull()
                ?: return@launch
            applyControls(scene, mutableState.value.controls)
            mutableState.update { current -> current.copy(scene = scene) }
            scene.isFrameShown
                .onEach { isFrameShown -> mutableState.update { current -> current.copy(isFrameShown = isFrameShown) } }
                .launchIn(mainCoroutineScope)
            scene.failure
                .filterNotNull()
                .onEach(::reportFailure)
                .launchIn(mainCoroutineScope)
        }
    }

    fun interface Factory {
        operator fun invoke(sampleScene: SampleScene): SceneFeature
    }

    private companion object {
        const val LOG_TAG = "SceneFeature"
    }
}

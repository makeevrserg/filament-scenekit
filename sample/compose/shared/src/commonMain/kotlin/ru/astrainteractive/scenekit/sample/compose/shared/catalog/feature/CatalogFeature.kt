package ru.astrainteractive.scenekit.sample.compose.shared.catalog.feature

import com.arkivanov.essenty.instancekeeper.InstanceKeeper
import io.github.vinceglb.filekit.PlatformFile
import io.github.vinceglb.filekit.extension
import io.github.vinceglb.filekit.readBytes
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.IO
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.getAndUpdate
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.sample.compose.shared.catalog.model.CatalogState
import ru.astrainteractive.scenekit.sample.compose.shared.catalog.model.UnsupportedSceneFileError
import ru.astrainteractive.scenekit.sample.compose.shared.scene.api.SceneFolderRepository
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene
import kotlin.coroutines.cancellation.CancellationException

internal class CatalogFeature(
    private val sceneFolderRepository: SceneFolderRepository,
    private val logger: SceneLogger
) : InstanceKeeper.Instance {
    private val mainCoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val mutableState = MutableStateFlow(CatalogState(isImporting = false, isImportFailed = false))
    private val importedScenesChannel = Channel<SampleScene>(Channel.BUFFERED)
    val state: StateFlow<CatalogState> = mutableState.asStateFlow()
    val importedScenes: Flow<SampleScene> = importedScenesChannel.receiveAsFlow()

    fun reportImportFailure(t: Throwable) {
        logger.error(
            LOG_TAG,
            "Scene import failed",
            t
        )
        mutableState.update { current -> current.copy(isImporting = false, isImportFailed = true) }
    }

    fun importScene(file: PlatformFile) {
        val previous = mutableState.getAndUpdate { current -> current.copy(isImporting = true, isImportFailed = false) }
        if (previous.isImporting) return
        mainCoroutineScope.launch {
            val result = withContext(Dispatchers.IO) {
                val bytes = runCatching {
                    file.takeIf { file.extension.equals(BUNDLE_EXTENSION, ignoreCase = true) }?.readBytes()
                }
                    .onFailure { t -> if (t is CancellationException) throw t }
                    .getOrElse { t -> return@withContext Result.failure(t) }
                    ?: return@withContext Result.failure(UnsupportedSceneFileError())
                sceneFolderRepository.saveCustomBundle(bytes)
            }
            result
                .onFailure(::reportImportFailure)
                .onSuccess {
                    mutableState.update { current -> current.copy(isImporting = false) }
                    importedScenesChannel.send(SampleScene.CUSTOM)
                }
        }
    }

    override fun onDestroy() {
        mainCoroutineScope.cancel()
    }

    fun interface Factory {
        operator fun invoke(): CatalogFeature
    }

    private companion object {
        const val LOG_TAG = "CatalogFeature"
        const val BUNDLE_EXTENSION = "sks"
    }
}

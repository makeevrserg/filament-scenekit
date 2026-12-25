package ru.astrainteractive.scenekit.sample.compose.shared.catalog.component

import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import com.arkivanov.decompose.ComponentContext
import com.arkivanov.essenty.instancekeeper.getOrCreate
import com.arkivanov.essenty.lifecycle.coroutines.coroutineScope
import io.github.vinceglb.filekit.dialogs.compose.rememberFilePickerLauncher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.onEach
import ru.astrainteractive.scenekit.sample.compose.shared.catalog.composable.CatalogScreenComposable
import ru.astrainteractive.scenekit.sample.compose.shared.catalog.feature.CatalogFeature
import ru.astrainteractive.scenekit.sample.compose.shared.catalog.util.buildSceneFileType
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene

internal class CatalogComponent(
    componentContext: ComponentContext,
    catalogFeatureFactory: CatalogFeature.Factory,
    private val onSceneSelectedCallback: OnSceneSelectedCallback
) : ComponentContext by componentContext {
    private val mainCoroutineScope = coroutineScope(Dispatchers.Main.immediate)
    private val catalogFeature = instanceKeeper.getOrCreate { catalogFeatureFactory.invoke() }

    @Composable
    fun Render(modifier: Modifier) {
        val state by catalogFeature.state.collectAsState()
        val filePickerLauncher = rememberFilePickerLauncher(
            type = remember { buildSceneFileType() },
            onError = catalogFeature::reportImportFailure,
            onResult = { file -> file?.let(catalogFeature::importScene) }
        )
        CatalogScreenComposable(
            state = state,
            scenes = SampleScene.entries,
            onSceneClick = { scene ->
                when (scene) {
                    SampleScene.WOOLGATHERING -> onSceneSelectedCallback.invoke(scene)
                    SampleScene.CUSTOM -> filePickerLauncher.launch()
                }
            },
            modifier = modifier
        )
    }

    init {
        catalogFeature.importedScenes
            .onEach(onSceneSelectedCallback::invoke)
            .launchIn(mainCoroutineScope)
    }

    fun interface OnSceneSelectedCallback {
        operator fun invoke(scene: SampleScene)
    }
}

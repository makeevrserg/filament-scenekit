package ru.astrainteractive.scenekit.sample.compose.shared.catalog.component

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import com.arkivanov.decompose.ComponentContext
import ru.astrainteractive.scenekit.sample.compose.shared.catalog.composable.CatalogScreenComposable
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene

internal class CatalogComponent(
    componentContext: ComponentContext,
    private val onSceneSelectedCallback: OnSceneSelectedCallback
) : ComponentContext by componentContext {
    @Composable
    fun Render(modifier: Modifier) {
        CatalogScreenComposable(
            scenes = SampleScene.entries,
            onSceneClick = onSceneSelectedCallback::invoke,
            modifier = modifier
        )
    }

    fun interface OnSceneSelectedCallback {
        operator fun invoke(scene: SampleScene)
    }

    fun interface Factory {
        operator fun invoke(
            componentContext: ComponentContext,
            onSceneSelectedCallback: OnSceneSelectedCallback
        ): CatalogComponent
    }
}

package ru.astrainteractive.scenekit.sample.compose.shared.root.component

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import com.arkivanov.decompose.ComponentContext
import com.arkivanov.decompose.extensions.compose.subscribeAsState
import com.arkivanov.decompose.router.stack.ChildStack
import com.arkivanov.decompose.router.stack.StackNavigation
import com.arkivanov.decompose.router.stack.childStack
import com.arkivanov.decompose.router.stack.pop
import com.arkivanov.decompose.router.stack.pushNew
import com.arkivanov.decompose.value.Value
import ru.astrainteractive.scenekit.sample.compose.shared.catalog.component.CatalogComponent
import ru.astrainteractive.scenekit.sample.compose.shared.catalog.feature.CatalogFeature
import ru.astrainteractive.scenekit.sample.compose.shared.root.composable.RootScreenComposable
import ru.astrainteractive.scenekit.sample.compose.shared.root.model.RootChild
import ru.astrainteractive.scenekit.sample.compose.shared.root.model.RootConfiguration
import ru.astrainteractive.scenekit.sample.compose.shared.scene.api.SceneControlsRepository
import ru.astrainteractive.scenekit.sample.compose.shared.scene.feature.SceneFeature
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene
import ru.astrainteractive.scenekit.sample.compose.shared.viewer.component.ViewerComponent

internal class DefaultRootComponent(
    componentContext: ComponentContext,
    private val catalogFeatureFactory: CatalogFeature.Factory,
    private val sceneFeatureFactory: SceneFeature.Factory,
    private val controlsRepository: SceneControlsRepository
) : RootComponent, ComponentContext by componentContext {
    private val navigation = StackNavigation<RootConfiguration>()
    private val childStack: Value<ChildStack<RootConfiguration, RootChild>> = childStack(
        source = navigation,
        serializer = RootConfiguration.serializer(),
        initialConfiguration = RootConfiguration.Catalog,
        handleBackButton = true,
        childFactory = ::buildChild
    )

    private fun openViewer(scene: SampleScene) {
        navigation.pushNew(RootConfiguration.Viewer(scene))
    }

    private fun closeViewer() {
        navigation.pop()
    }

    private fun buildChild(
        configuration: RootConfiguration,
        childContext: ComponentContext
    ): RootChild {
        return when (configuration) {
            RootConfiguration.Catalog -> RootChild.Catalog(
                catalogComponent = CatalogComponent(
                    componentContext = childContext,
                    catalogFeatureFactory = catalogFeatureFactory,
                    onSceneSelectedCallback = ::openViewer
                )
            )
            is RootConfiguration.Viewer -> RootChild.Viewer(
                viewerComponent = ViewerComponent(
                    componentContext = childContext,
                    sampleScene = configuration.scene,
                    sceneFeatureFactory = sceneFeatureFactory,
                    controlsRepository = controlsRepository,
                    onBackCallback = ::closeViewer
                )
            )
        }
    }

    @Composable
    override fun Render(modifier: Modifier) {
        val stack by childStack.subscribeAsState()
        RootScreenComposable(childStack = stack, modifier = modifier)
    }
}

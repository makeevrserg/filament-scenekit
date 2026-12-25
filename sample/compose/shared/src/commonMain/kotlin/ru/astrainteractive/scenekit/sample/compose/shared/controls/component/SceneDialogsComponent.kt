package ru.astrainteractive.scenekit.sample.compose.shared.controls.component

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import com.arkivanov.decompose.ComponentContext
import com.arkivanov.decompose.extensions.compose.subscribeAsState
import com.arkivanov.decompose.router.slot.ChildSlot
import com.arkivanov.decompose.router.slot.SlotNavigation
import com.arkivanov.decompose.router.slot.activate
import com.arkivanov.decompose.router.slot.childSlot
import com.arkivanov.decompose.router.slot.dismiss
import com.arkivanov.decompose.value.Value
import ru.astrainteractive.scenekit.sample.compose.shared.controls.model.SceneDialogConfiguration
import ru.astrainteractive.scenekit.sample.compose.shared.scene.api.SceneControlsRepository
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene

internal class SceneDialogsComponent(
    componentContext: ComponentContext,
    private val controlsRepository: SceneControlsRepository
) : ComponentContext by componentContext {
    private val navigation = SlotNavigation<SceneDialogConfiguration>()
    private val childSlot: Value<ChildSlot<SceneDialogConfiguration, SceneControlsComponent>> = childSlot(
        source = navigation,
        serializer = SceneDialogConfiguration.serializer(),
        handleBackButton = true,
        childFactory = ::buildChild
    )

    fun showControls(scene: SampleScene) {
        navigation.activate(SceneDialogConfiguration(scene))
    }

    fun dismiss() {
        navigation.dismiss()
    }

    private fun buildChild(
        configuration: SceneDialogConfiguration,
        childContext: ComponentContext
    ): SceneControlsComponent {
        return SceneControlsComponent(
            componentContext = childContext,
            scene = configuration.scene,
            controlsRepository = controlsRepository,
            onDismissedCallback = ::dismiss
        )
    }

    @Composable
    fun Render(modifier: Modifier) {
        val slot by childSlot.subscribeAsState()
        slot.child?.instance?.Render(modifier)
    }
}

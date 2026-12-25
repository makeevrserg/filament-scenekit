package ru.astrainteractive.scenekit.sample.compose.shared.controls.component

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import com.arkivanov.decompose.ComponentContext
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene

internal interface SceneDialogsComponent {
    fun showControls(scene: SampleScene)

    fun dismiss()

    @Composable
    fun Render(modifier: Modifier)

    fun interface Factory {
        operator fun invoke(componentContext: ComponentContext): SceneDialogsComponent
    }
}

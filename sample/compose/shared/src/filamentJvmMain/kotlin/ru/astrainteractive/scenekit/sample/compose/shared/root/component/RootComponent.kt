package ru.astrainteractive.scenekit.sample.compose.shared.root.component

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

public interface RootComponent {
    @Composable
    public fun Render(modifier: Modifier)
}

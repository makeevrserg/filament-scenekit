package ru.astrainteractive.scenekit.sample.compose.shared.root.component

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

interface RootComponent {
    @Composable
    fun Render(modifier: Modifier)
}

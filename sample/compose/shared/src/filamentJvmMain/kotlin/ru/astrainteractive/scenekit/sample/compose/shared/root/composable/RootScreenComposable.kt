package ru.astrainteractive.scenekit.sample.compose.shared.root.composable

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import com.arkivanov.decompose.extensions.compose.stack.Children
import com.arkivanov.decompose.extensions.compose.stack.animation.fade
import com.arkivanov.decompose.extensions.compose.stack.animation.plus
import com.arkivanov.decompose.extensions.compose.stack.animation.slide
import com.arkivanov.decompose.extensions.compose.stack.animation.stackAnimation
import com.arkivanov.decompose.router.stack.ChildStack
import ru.astrainteractive.scenekit.sample.compose.shared.root.model.RootChild
import ru.astrainteractive.scenekit.sample.compose.shared.root.model.RootConfiguration

@Composable
private fun RootChildComposable(
    child: RootChild,
    modifier: Modifier = Modifier
) {
    when (child) {
        is RootChild.Catalog -> child.catalogComponent.Render(modifier)
        is RootChild.Viewer -> child.viewerComponent.Render(modifier)
    }
}

@Composable
internal fun RootScreenComposable(
    childStack: ChildStack<RootConfiguration, RootChild>,
    modifier: Modifier = Modifier
) {
    val colorScheme = if (isSystemInDarkTheme()) darkColorScheme() else lightColorScheme()
    MaterialTheme(colorScheme = colorScheme) {
        Surface(modifier = modifier.fillMaxSize()) {
            Children(
                stack = childStack,
                modifier = Modifier.fillMaxSize(),
                animation = stackAnimation(fade() + slide())
            ) { child ->
                RootChildComposable(child = child.instance, modifier = Modifier.fillMaxSize())
            }
        }
    }
}

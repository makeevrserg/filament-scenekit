package ru.astrainteractive.scenekit.sample.compose.desktop

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.type
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Window
import androidx.compose.ui.window.application
import androidx.compose.ui.window.rememberWindowState
import com.arkivanov.decompose.DefaultComponentContext
import com.arkivanov.decompose.extensions.compose.lifecycle.LifecycleController
import com.arkivanov.essenty.backhandler.BackDispatcher
import com.arkivanov.essenty.lifecycle.LifecycleRegistry
import ru.astrainteractive.scenekit.sample.compose.desktop.di.RootModule
import java.util.concurrent.FutureTask
import javax.swing.SwingUtilities

fun main() {
    val rootModule = RootModule()
    val lifecycle = LifecycleRegistry()
    val backDispatcher = BackDispatcher()
    val componentContext = DefaultComponentContext(lifecycle = lifecycle, backHandler = backDispatcher)
    val rootComponent = FutureTask { rootModule.sharedModule.buildRootComponent(componentContext) }
        .also(SwingUtilities::invokeAndWait)
        .get()

    application(exitProcessOnExit = false) {
        val windowState = rememberWindowState(size = DpSize(420.dp, 900.dp))
        LifecycleController(lifecycle, windowState)

        Window(
            onCloseRequest = ::exitApplication,
            state = windowState,
            title = "SceneKit Sample",
            onKeyEvent = { event ->
                (event.key == Key.Escape && event.type == KeyEventType.KeyDown) && backDispatcher.back()
            }
        ) {
            rootComponent.Render(Modifier.fillMaxSize())
        }
    }

    rootModule.sharedModule.close()
}

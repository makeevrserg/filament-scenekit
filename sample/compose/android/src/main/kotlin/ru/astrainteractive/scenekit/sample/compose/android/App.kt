package ru.astrainteractive.scenekit.sample.compose.android

import android.app.Application
import ru.astrainteractive.scenekit.sample.compose.android.di.RootModule

internal class App : Application() {
    internal val rootModule: RootModule by lazy {
        RootModule(context = this)
    }
}

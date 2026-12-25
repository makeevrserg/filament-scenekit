package ru.astrainteractive.scenekit.sample.compose.desktop.di

import okio.FileSystem
import ru.astrainteractive.scenekit.sample.compose.shared.di.SharedModule

internal class RootModule {
    val sharedModule: SharedModule by lazy {
        SharedModule(fileSystem = FileSystem.RESOURCES)
    }
}

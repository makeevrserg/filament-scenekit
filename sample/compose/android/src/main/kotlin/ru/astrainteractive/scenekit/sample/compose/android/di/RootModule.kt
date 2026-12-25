package ru.astrainteractive.scenekit.sample.compose.android.di

import android.content.Context
import okio.assetfilesystem.asFileSystem
import ru.astrainteractive.scenekit.sample.compose.shared.di.SharedModule

internal class RootModule(private val context: Context) {
    val sharedModule: SharedModule by lazy {
        SharedModule(fileSystem = context.assets.asFileSystem())
    }
}

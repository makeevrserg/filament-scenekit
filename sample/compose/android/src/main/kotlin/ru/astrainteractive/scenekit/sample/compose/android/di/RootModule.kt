package ru.astrainteractive.scenekit.sample.compose.android.di

import android.content.Context
import okio.FileSystem
import okio.Path.Companion.toOkioPath
import okio.assetfilesystem.asFileSystem
import ru.astrainteractive.scenekit.sample.compose.shared.di.SharedModule

internal class RootModule(private val context: Context) {
    val sharedModule: SharedModule by lazy {
        SharedModule(
            assetFileSystem = context.assets.asFileSystem(),
            storageFileSystem = FileSystem.SYSTEM,
            storageDirectory = context.filesDir.toOkioPath()
        )
    }
}

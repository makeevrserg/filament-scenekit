package ru.astrainteractive.scenekit.core.folder.okio

import android.content.res.AssetManager
import okio.Path.Companion.toPath
import okio.assetfilesystem.asFileSystem
import java.io.FileNotFoundException

private const val BUNDLE_EXTENSION = ".sks"

public fun openAndroidAssetSceneFolder(
    assets: AssetManager,
    assetPath: String,
): SceneFolder {
    val normalized = assetPath.removePrefix("/")
    if (normalized.endsWith(BUNDLE_EXTENSION, ignoreCase = true)) {
        val openedFd = try {
            assets.openFd(normalized)
        } catch (_: FileNotFoundException) {
            null
        }
        if (openedFd != null) {
            return SceneFolder(
                fileSystem = assets.asFileSystem(),
                root = normalized.toPath(),
                bundleSource = AssetFdBundleSource(
                    assets = assets,
                    assetPath = normalized,
                    initialDescriptor = openedFd,
                ),
            )
        }
    }
    return SceneFolder(
        fileSystem = assets.asFileSystem(),
        root = normalized.toPath(),
    )
}

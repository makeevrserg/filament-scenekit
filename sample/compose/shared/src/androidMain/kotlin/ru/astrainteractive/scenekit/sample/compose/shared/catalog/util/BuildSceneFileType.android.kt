package ru.astrainteractive.scenekit.sample.compose.shared.catalog.util

import io.github.vinceglb.filekit.dialogs.FileKitType

internal actual fun buildSceneFileType(): FileKitType {
    return FileKitType.File("sks", "bin")
}

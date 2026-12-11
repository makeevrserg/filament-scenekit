package com.flipperdevices.scenekit.core.folder

import okio.BufferedSource
import okio.FileNotFoundException
import okio.FileSystem
import okio.Path

public class SceneFolder(private val fileSystem: FileSystem, private val root: Path) {
    public val name: String get() = root.name

    internal fun exists(relative: String): Boolean = fileSystem.exists(root / relative)

    internal fun bytes(relative: String): ByteArray = fileSystem.read(root / relative) { readByteArray() }

    internal fun text(relative: String): String = fileSystem.read(root / relative) { readUtf8() }

    internal fun <T> readOrNull(relative: String, readerAction: BufferedSource.() -> T): T? = try {
        fileSystem.read(root / relative, readerAction)
    } catch (_: FileNotFoundException) {
        null
    }
}

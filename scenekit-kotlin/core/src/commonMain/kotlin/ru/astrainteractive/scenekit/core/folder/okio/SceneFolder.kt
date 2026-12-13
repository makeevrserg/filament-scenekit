package ru.astrainteractive.scenekit.core.folder.okio

import okio.BufferedSource
import okio.FileNotFoundException
import okio.FileSystem
import okio.Path

public class SceneFolder(
    private val fileSystem: FileSystem,
    private val root: Path,
) {
    public val name: String
        get() = root.name

    internal fun exists(relative: String): Boolean = fileSystem.exists(root / relative)

    internal fun readBytes(relative: String): ByteArray = fileSystem.read(root / relative) { readByteArray() }

    internal fun readText(relative: String): String = fileSystem.read(root / relative) { readUtf8() }

    internal fun <T> readOrNull(relative: String, readerAction: BufferedSource.() -> T): T? {
        return try {
            fileSystem.read(root / relative, readerAction)
        } catch (_: FileNotFoundException) {
            null
        }
    }
}

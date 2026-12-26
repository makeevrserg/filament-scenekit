package ru.astrainteractive.scenekit.core.folder.okio

import okio.Buffer
import okio.BufferedSource
import okio.FileNotFoundException
import okio.FileSystem
import okio.Path
import ru.astrainteractive.scenekit.core.folder.api.BundleByteSource
import ru.astrainteractive.scenekit.core.folder.util.resolveDefaultMaterialProfile

public class SceneFolder internal constructor(
    private val fileSystem: FileSystem,
    private val root: Path,
    bundleSource: BundleByteSource?,
) {
    internal val bundleArchive: SceneBundleArchive? = when {
        bundleSource != null -> SceneBundleArchive(
            source = bundleSource,
            materialProfile = resolveDefaultMaterialProfile(),
        )
        isBundlePath(fileSystem, root) -> SceneBundleArchive(
            fileSystem = fileSystem,
            path = root,
            materialProfile = resolveDefaultMaterialProfile(),
        )
        else -> null
    }

    public val name: String
        get() = if (root.name.endsWith(BUNDLE_EXTENSION, ignoreCase = true)) {
            root.name.dropLast(BUNDLE_EXTENSION.length)
        } else {
            root.name
        }

    public constructor(
        fileSystem: FileSystem,
        root: Path,
    ) : this(
        fileSystem = fileSystem,
        root = root,
        bundleSource = null,
    )

    internal fun exists(relative: String): Boolean {
        val archive = bundleArchive
        if (archive != null) return archive.exists(relative)
        return fileSystem.exists(root / relative)
    }

    internal fun readBytes(relative: String): ByteArray {
        val archive = bundleArchive
        if (archive != null) {
            return archive.readSlice(relative) { bytes, offset, length ->
                bytes.copyOfRange(offset, offset + length)
            } ?: throw FileNotFoundException("Missing scene bundle entry: $relative")
        }
        return fileSystem.read(root / relative) { readByteArray() }
    }

    internal fun readText(relative: String): String {
        val archive = bundleArchive
        if (archive != null) {
            return archive.readSlice(relative) { bytes, offset, length ->
                bytes.decodeToString(offset, offset + length)
            } ?: throw FileNotFoundException("Missing scene bundle entry: $relative")
        }
        return fileSystem.read(root / relative) { readUtf8() }
    }

    internal fun <T> readOrNull(relative: String, readerAction: BufferedSource.() -> T): T? {
        val archive = bundleArchive
        if (archive != null) {
            return archive.readSlice(relative) { bytes, offset, length ->
                val buffer = Buffer().write(
                    source = bytes,
                    offset = offset,
                    byteCount = length,
                )
                readerAction.invoke(buffer)
            }
        }
        return try {
            fileSystem.read(root / relative, readerAction)
        } catch (_: FileNotFoundException) {
            null
        }
    }

    internal fun releaseCache() {
        bundleArchive?.releaseCache()
    }

    private companion object {
        const val BUNDLE_EXTENSION = ".sks"

        fun isBundlePath(fileSystem: FileSystem, root: Path): Boolean {
            if (root.name.endsWith(BUNDLE_EXTENSION, ignoreCase = true)) return true
            return fileSystem.metadataOrNull(root)?.isRegularFile == true
        }
    }
}

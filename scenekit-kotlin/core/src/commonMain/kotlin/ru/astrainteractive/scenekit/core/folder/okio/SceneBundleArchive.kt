package ru.astrainteractive.scenekit.core.folder.okio

import okio.FileSystem
import okio.Path
import ru.astrainteractive.scenekit.core.folder.api.BundleByteSource
import ru.astrainteractive.scenekit.core.folder.model.BundleCompression
import ru.astrainteractive.scenekit.core.folder.model.BundleEntry
import ru.astrainteractive.scenekit.core.folder.model.BundleIndex
import ru.astrainteractive.scenekit.core.folder.model.MaterialProfile
import ru.astrainteractive.scenekit.core.folder.util.decompressBundleZstd
import ru.astrainteractive.scenekit.core.folder.util.readBundleIndex
import ru.astrainteractive.scenekit.core.folder.util.withBundleLock

internal class SceneBundleArchive(
    private val source: BundleByteSource,
    private val materialProfile: MaterialProfile,
) {
    private val indexLock = Any()
    private var index: BundleIndex? = null
    private var streamLocks: Array<Any> = emptyArray()
    private var streams: Array<ByteArray?> = emptyArray()

    constructor(
        fileSystem: FileSystem,
        path: Path,
        materialProfile: MaterialProfile,
    ) : this(
        source = FileHandleBundleSource(
            fileSystem = fileSystem,
            path = path,
        ),
        materialProfile = materialProfile,
    )

    private fun ensureIndex(): BundleIndex {
        return withBundleLock(indexLock) {
            index?.let { existing -> return@withBundleLock existing }
            val parsed = readBundleIndex(source)
            streamLocks = Array(parsed.streams.size) { Any() }
            streams = arrayOfNulls(parsed.streams.size)
            index = parsed
            parsed
        }
    }

    private fun resolveEntry(bundleIndex: BundleIndex, relative: String): BundleEntry? {
        val normalized = relative.removePrefix("/")
        val isDesktop = materialProfile == MaterialProfile.DESKTOP
        val isMaterialFile = normalized.startsWith(MATERIALS_PREFIX)
        val isFilamat = normalized.endsWith(FILAMAT_SUFFIX)
        if (isDesktop && isMaterialFile && isFilamat) {
            val desktopPath = DESKTOP_MATERIALS_PREFIX + normalized.removePrefix(MATERIALS_PREFIX)
            bundleIndex.entries[desktopPath]?.let { entry -> return entry }
        }
        return bundleIndex.entries[normalized]
    }

    fun exists(relative: String): Boolean = resolveEntry(ensureIndex(), relative) != null

    fun <T> readSlice(
        relative: String,
        action: (bytes: ByteArray, offset: Int, length: Int) -> T,
    ): T? {
        val bundleIndex = ensureIndex()
        val entry = resolveEntry(bundleIndex, relative) ?: return null
        val streamIndex = entry.streamIndex
        val stream = withBundleLock(streamLocks[streamIndex]) {
            streams[streamIndex]?.let { cached -> return@withBundleLock cached }
            val meta = bundleIndex.streams[streamIndex]
            val payload = source.readAt(meta.dataOffset, meta.compressedLength)
            val decoded = when (meta.compression) {
                BundleCompression.RAW -> payload
                BundleCompression.ZSTD -> decompressBundleZstd(payload, meta.uncompressedLength)
            }
            streams[streamIndex] = decoded
            decoded
        }
        return action.invoke(
            stream,
            entry.offset,
            entry.length,
        )
    }

    fun releaseCache() {
        val locks = withBundleLock(indexLock) { streamLocks }
        locks.forEachIndexed { streamIndex, streamLock ->
            withBundleLock(streamLock) {
                streams[streamIndex] = null
            }
        }
        source.close()
    }

    private companion object {
        const val MATERIALS_PREFIX = "materials/"
        const val DESKTOP_MATERIALS_PREFIX = "materials-desktop/"
        const val FILAMAT_SUFFIX = ".filamat"
    }
}

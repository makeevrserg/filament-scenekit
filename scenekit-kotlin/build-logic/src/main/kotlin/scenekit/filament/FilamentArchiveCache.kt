/*
 * Adapted from Filament KMP (https://github.com/Erkko68/filament-kmp),
 * build-logic/src/main/kotlin/buildlogic/prebuilts/ArchiveCache.kt,
 * licensed under the Apache License, Version 2.0.
 * Modified for scenekit-jvm-native.
 */
package scenekit.filament

import org.gradle.api.logging.Logger
import java.io.File
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URI
import java.nio.file.Files
import java.nio.file.StandardCopyOption
import java.util.UUID
import kotlin.time.Duration.Companion.seconds

private val CONNECT_TIMEOUT = 30.seconds
private val READ_TIMEOUT = 180.seconds
private const val BUFFER_SIZE = 1 shl 16

private fun fetchCachedArchive(
    cacheDir: File,
    name: String,
    url: String,
    logger: Logger,
): File {
    val cached = cacheDir.resolve(name)
    if (cached.isFile) {
        logger.lifecycle("  cached: $name")
        return cached
    }
    cacheDir.mkdirs()
    logger.lifecycle("  download: $url")
    val tmp = File(cacheDir, "$name.${ProcessHandle.current().pid()}.${UUID.randomUUID()}.part")
    try {
        val connection = URI(url).toURL().openConnection() as HttpURLConnection
        connection.connectTimeout = CONNECT_TIMEOUT.inWholeMilliseconds.toInt()
        connection.readTimeout = READ_TIMEOUT.inWholeMilliseconds.toInt()
        connection.instanceFollowRedirects = true
        connection.inputStream.use { input ->
            tmp.outputStream().use { output -> input.copyTo(output, BUFFER_SIZE) }
        }
        try {
            Files.move(
                tmp.toPath(),
                cached.toPath(),
                StandardCopyOption.ATOMIC_MOVE,
            )
        } catch (t: IOException) {
            if (!cached.isFile) throw t
        }
    } finally {
        tmp.delete()
    }
    return cached
}

internal fun fetchFilamentRelease(
    cacheDir: File,
    version: String,
    asset: String,
    logger: Logger,
): File {
    return fetchCachedArchive(
        cacheDir = cacheDir,
        name = "filament-v$version-$asset.tgz",
        url = "https://github.com/busy-app/filament/releases/download/v$version/filament-v$version-$asset.tgz",
        logger = logger,
    )
}

internal fun fetchFilamentSource(
    cacheDir: File,
    version: String,
    logger: Logger,
): File {
    return fetchCachedArchive(
        cacheDir = cacheDir,
        name = "filament-src-v$version.tar.gz",
        url = "https://github.com/busy-app/filament/archive/refs/tags/v$version.tar.gz",
        logger = logger,
    )
}

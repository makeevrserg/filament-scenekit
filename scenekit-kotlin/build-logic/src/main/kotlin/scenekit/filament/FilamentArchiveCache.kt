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

internal object FilamentArchiveCache {
    private const val CONNECT_TIMEOUT_MS = 30_000
    private const val READ_TIMEOUT_MS = 180_000
    private const val BUFFER_SIZE = 1 shl 16

    fun fetchRelease(cacheDir: File, version: String, asset: String, logger: Logger): File = fetch(
        cacheDir = cacheDir,
        name = "filament-v$version-$asset.tgz",
        url = "https://github.com/google/filament/releases/download/v$version/filament-v$version-$asset.tgz",
        logger = logger,
    )

    fun fetchSource(cacheDir: File, version: String, logger: Logger): File = fetch(
        cacheDir = cacheDir,
        name = "filament-src-v$version.tar.gz",
        url = "https://github.com/google/filament/archive/refs/tags/v$version.tar.gz",
        logger = logger,
    )

    private fun fetch(cacheDir: File, name: String, url: String, logger: Logger): File {
        val cached = cacheDir.resolve(name)
        if (cached.isFile) {
            logger.lifecycle("  cached: $name")
            return cached
        }
        cacheDir.mkdirs()
        logger.lifecycle("  download: $url")
        val tmp = File(cacheDir, "$name.${ProcessHandle.current().pid()}.${System.nanoTime()}.part")
        try {
            val connection = URI(url).toURL().openConnection() as HttpURLConnection
            connection.connectTimeout = CONNECT_TIMEOUT_MS
            connection.readTimeout = READ_TIMEOUT_MS
            connection.instanceFollowRedirects = true
            connection.inputStream.use { input ->
                tmp.outputStream().use { output -> input.copyTo(output, BUFFER_SIZE) }
            }
            try {
                Files.move(tmp.toPath(), cached.toPath(), StandardCopyOption.ATOMIC_MOVE)
            } catch (e: IOException) {
                if (!cached.isFile) throw e
            }
        } finally {
            tmp.delete()
        }
        return cached
    }
}

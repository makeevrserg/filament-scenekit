/*
 * Adapted from Filament KMP (https://github.com/Erkko68/filament-kmp),
 * build-logic/src/main/kotlin/buildlogic/prebuilts/TarExtraction.kt,
 * licensed under the Apache License, Version 2.0.
 * Modified for scenekit-jvm-native selective source and library extraction.
 */
package scenekit.filament

import org.apache.commons.compress.archivers.tar.TarArchiveEntry
import org.apache.commons.compress.archivers.tar.TarArchiveInputStream
import java.io.File
import java.util.zip.GZIPInputStream

internal object TarArchive {
    private val LIB_EXTENSIONS = listOf(".a", ".lib")

    fun forEachFile(tarball: File, action: (TarArchiveEntry, TarArchiveInputStream) -> Unit) {
        TarArchiveInputStream(GZIPInputStream(tarball.inputStream().buffered())).use { tar ->
            var entry = tar.nextEntry
            while (entry != null) {
                if (entry.isFile) action(entry, tar)
                entry = tar.nextEntry
            }
        }
    }

    fun extractLibs(tarball: File, prefix: String, outDir: File): Int {
        outDir.mkdirs()
        val normalizedPrefix = prefix.trimEnd('/') + "/"
        var count = 0
        forEachFile(tarball) { entry, tar ->
            val name = entry.name.removePrefix("./")
            val base = name.substringAfterLast('/')
            if (name.startsWith(normalizedPrefix) && LIB_EXTENSIONS.any(base::endsWith)) {
                outDir.resolve(base).outputStream().use { output -> tar.copyTo(output) }
                count++
            }
        }
        return count
    }

    fun extractSubtree(tarball: File, prefixes: List<String>, outDir: File, stripTopDir: Boolean): Int {
        outDir.mkdirs()
        val destRoot = outDir.toPath().toAbsolutePath().normalize()
        var count = 0
        forEachFile(tarball) { entry, tar ->
            val raw = entry.name.removePrefix("./")
            val relative = if (stripTopDir) raw.substringAfter('/', "") else raw
            if (relative.isEmpty()) return@forEachFile
            if (prefixes.none { prefix -> relative == prefix || relative.startsWith(prefix) }) return@forEachFile
            val target = destRoot.resolve(relative).normalize()
            check(target.startsWith(destRoot)) { "Tar entry escapes destination: ${entry.name}" }
            target.parent.toFile().mkdirs()
            target.toFile().outputStream().use { output -> tar.copyTo(output) }
            count++
        }
        return count
    }
}

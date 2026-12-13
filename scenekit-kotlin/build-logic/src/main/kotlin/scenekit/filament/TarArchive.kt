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

private val LIB_EXTENSIONS = listOf(".a", ".lib")

internal fun forEachTarFile(
    tarball: File,
    action: (TarArchiveEntry, TarArchiveInputStream) -> Unit,
) {
    TarArchiveInputStream(GZIPInputStream(tarball.inputStream().buffered())).use { tar ->
        var entry = tar.nextEntry
        while (entry != null) {
            if (entry.isFile) action.invoke(entry, tar)
            entry = tar.nextEntry
        }
    }
}

internal fun extractTarLibs(
    tarball: File,
    prefix: String,
    outDir: File,
): Int {
    outDir.mkdirs()
    val normalizedPrefix = prefix.trimEnd('/') + "/"
    var count = 0
    forEachTarFile(tarball) { entry, tar ->
        val name = entry.name.removePrefix("./")
        val base = name.substringAfterLast('/')
        if (name.startsWith(normalizedPrefix) && LIB_EXTENSIONS.any(base::endsWith)) {
            outDir.resolve(base).outputStream().use { output -> tar.copyTo(output) }
            count++
        }
    }
    return count
}

package scenekit.filament

import org.gradle.api.DefaultTask
import org.gradle.api.file.DirectoryProperty
import org.gradle.api.provider.Property
import org.gradle.api.tasks.Input
import org.gradle.api.tasks.Internal
import org.gradle.api.tasks.OutputDirectory
import org.gradle.api.tasks.TaskAction
import java.io.File

abstract class FetchFilamentSourcesTask : DefaultTask() {
    @get:Input
    abstract val filamentVersion: Property<String>

    @get:OutputDirectory
    abstract val javaDir: DirectoryProperty

    @get:OutputDirectory
    abstract val kotlinDir: DirectoryProperty

    @get:OutputDirectory
    abstract val nativeSourceDir: DirectoryProperty

    @get:Internal
    abstract val cacheDir: DirectoryProperty

    @TaskAction
    fun fetch() {
        val version = filamentVersion.get()
        val javaOut = javaDir.get().asFile
        val kotlinOut = kotlinDir.get().asFile
        val nativeOut = nativeSourceDir.get().asFile

        val stampFile = nativeOut.resolve(STAMP_FILE)
        val expectedStamp = "$version|$LAYOUT_VERSION"
        if (stampFile.isFile && stampFile.readText().trim() == expectedStamp) return

        javaOut.listFiles()?.forEach(File::deleteRecursively)
        kotlinOut.listFiles()?.forEach(File::deleteRecursively)
        nativeOut.listFiles()?.forEach(File::deleteRecursively)

        val tarball = FilamentArchiveCache.fetchSource(cacheDir.get().asFile, version, logger)

        var javaCount = 0
        var kotlinCount = 0
        var nativeCount = 0

        TarArchive.forEachFile(tarball) { entry, tar ->
            val raw = entry.name.removePrefix("./")
            val relative = raw.substringAfter('/', "")
            if (relative.isEmpty()) return@forEachFile

            when {
                relative.startsWith(FILAMENT_JAVA_PREFIX) -> {
                    val pkgPath = relative.removePrefix(FILAMENT_JAVA_PREFIX)
                    if (shouldIncludeJavaSource(pkgPath)) {
                        writeFile(javaOut, pkgPath, tar)
                        javaCount++
                    }
                }
                relative == KTX1_LOADER_PATH -> {
                    writeFile(kotlinOut, "com/google/android/filament/utils/KTX1Loader.kt", tar)
                    kotlinCount++
                }
                NATIVE_PREFIXES.any { prefix -> relative == prefix || relative.startsWith(prefix) } -> {
                    writeFile(nativeOut, relative, tar)
                    nativeCount++
                }
            }
        }

        check(javaCount > 0) { "No Filament Java sources extracted from ${tarball.name}" }
        check(kotlinCount == 1) { "KTX1Loader.kt not found in ${tarball.name}" }
        check(nativeCount > 0) { "No Filament JNI C++ sources extracted from ${tarball.name}" }

        stampFile.writeText("$expectedStamp\n")
        logger.lifecycle("Extracted Filament v$version sources: $javaCount Java, $kotlinCount Kotlin, $nativeCount native files")
    }

    private fun shouldIncludeJavaSource(pkgPath: String): Boolean {
        if (!pkgPath.endsWith(".java")) return false
        if (pkgPath.startsWith("com/google/android/filament/android/")) return false
        val fileName = pkgPath.substringAfterLast('/')
        return fileName !in EXCLUDED_JAVA_FILES
    }

    private fun writeFile(root: File, relative: String, input: java.io.InputStream) {
        val base = root.toPath().toAbsolutePath().normalize()
        val dest = base.resolve(relative).normalize()
        check(dest.startsWith(base)) { "Entry escapes output directory: $relative" }
        dest.parent.toFile().mkdirs()
        dest.toFile().outputStream().use { output -> input.copyTo(output) }
    }

    private companion object {
        const val STAMP_FILE = ".filament-sources-stamp"
        const val LAYOUT_VERSION = "1"
        const val FILAMENT_JAVA_PREFIX = "android/filament-android/src/main/java/"
        const val KTX1_LOADER_PATH = "android/filament-utils-android/src/main/java/com/google/android/filament/utils/KTX1Loader.kt"

        val EXCLUDED_JAVA_FILES = setOf(
            "AndroidPlatform.java",
            "AndroidPlatform21.java",
            "Filament.java",
        )

        val NATIVE_PREFIXES = listOf(
            "android/filament-android/src/main/cpp/",
            "android/common/",
            "filament/backend/include/",
            "filament/backend/src/VirtualMachineEnv.cpp",
            "libs/utils/include/",
            "libs/bluevk/include/",
            "third_party/robin-map/",
            "third_party/perfetto/",
        )
    }
}

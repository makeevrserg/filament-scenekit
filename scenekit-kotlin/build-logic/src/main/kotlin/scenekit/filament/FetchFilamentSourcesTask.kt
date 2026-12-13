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

    private fun selectDestination(
        relative: String,
        javaOut: File,
        kotlinOut: File,
        nativeOut: File,
    ): ExtractedTarget? {
        return when {
            relative.startsWith(FILAMENT_JAVA_PREFIX) -> {
                val pkgPath = relative.removePrefix(FILAMENT_JAVA_PREFIX)
                val isAndroidJava = pkgPath.startsWith("com/google/android/filament/android/")
                val isExcluded = pkgPath.substringAfterLast('/') in EXCLUDED_JAVA_FILES
                if (pkgPath.endsWith(".java") && !isAndroidJava && !isExcluded) {
                    ExtractedTarget(
                        kind = TargetKind.JAVA,
                        root = javaOut,
                        relative = pkgPath,
                    )
                } else {
                    null
                }
            }
            relative == KTX1_LOADER_PATH -> ExtractedTarget(
                kind = TargetKind.KOTLIN,
                root = kotlinOut,
                relative = "com/google/android/filament/utils/KTX1Loader.kt",
            )
            NATIVE_PREFIXES.any { prefix -> relative == prefix || relative.startsWith(prefix) } -> ExtractedTarget(
                kind = TargetKind.NATIVE,
                root = nativeOut,
                relative = relative,
            )
            else -> null
        }
    }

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
        val tarball = fetchFilamentSource(
            cacheDir = cacheDir.get().asFile,
            version = version,
            logger = logger,
        )
        val counts = IntArray(TargetKind.entries.size)
        forEachTarFile(tarball) { entry, tar ->
            val relative = entry.name.removePrefix("./").substringAfter('/', "")
            if (relative.isEmpty()) return@forEachTarFile
            val target = selectDestination(
                relative = relative,
                javaOut = javaOut,
                kotlinOut = kotlinOut,
                nativeOut = nativeOut,
            ) ?: return@forEachTarFile
            val base = target.root.toPath().toAbsolutePath().normalize()
            val dest = base.resolve(target.relative).normalize()
            check(dest.startsWith(base)) { "Entry escapes output directory: ${target.relative}" }
            dest.parent.toFile().mkdirs()
            dest.toFile().outputStream().use { output -> tar.copyTo(output) }
            counts[target.kind.ordinal]++
        }
        val javaCount = counts[TargetKind.JAVA.ordinal]
        val kotlinCount = counts[TargetKind.KOTLIN.ordinal]
        val nativeCount = counts[TargetKind.NATIVE.ordinal]
        check(javaCount > 0) { "No Filament Java sources extracted from ${tarball.name}" }
        check(kotlinCount == 1) { "KTX1Loader.kt not found in ${tarball.name}" }
        check(nativeCount > 0) { "No Filament JNI C++ sources extracted from ${tarball.name}" }
        stampFile.writeText("$expectedStamp\n")
        val summary = "Extracted Filament v$version sources: " +
            "$javaCount Java, $kotlinCount Kotlin, $nativeCount native files"
        logger.lifecycle(summary)
    }

    private enum class TargetKind {
        JAVA,
        KOTLIN,
        NATIVE,
    }

    private data class ExtractedTarget(
        val kind: TargetKind,
        val root: File,
        val relative: String,
    )

    private companion object {
        const val STAMP_FILE = ".filament-sources-stamp"
        const val LAYOUT_VERSION = "1"
        const val FILAMENT_JAVA_PREFIX = "android/filament-android/src/main/java/"
        const val KTX1_LOADER_PATH = "android/filament-utils-android/src/main/java/" +
            "com/google/android/filament/utils/KTX1Loader.kt"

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

package scenekit.filament

import org.gradle.api.DefaultTask
import org.gradle.api.file.DirectoryProperty
import org.gradle.api.provider.Property
import org.gradle.api.tasks.Input
import org.gradle.api.tasks.Internal
import org.gradle.api.tasks.OutputDirectory
import org.gradle.api.tasks.TaskAction

abstract class FetchFilamentPrebuiltsTask : DefaultTask() {
    @get:Input
    abstract val filamentVersion: Property<String>

    @get:Input
    abstract val target: Property<FilamentDesktopTarget>

    @get:OutputDirectory
    abstract val outputDir: DirectoryProperty

    @get:Internal
    abstract val cacheDir: DirectoryProperty

    @TaskAction
    fun fetch() {
        val version = filamentVersion.get()
        val targetValue = target.get()
        val out = outputDir.get().asFile
        val stampFile = out.resolve(STAMP_FILE)
        val expectedStamp = "$version|${targetValue.id}|${targetValue.libPrefix}"
        if (stampFile.isFile && stampFile.readText().trim() == expectedStamp) return

        out.listFiles()?.forEach { child -> child.deleteRecursively() }
        val tarball = FilamentArchiveCache.fetchRelease(
            cacheDir = cacheDir.get().asFile,
            version = version,
            asset = targetValue.releaseAsset,
            logger = logger,
        )

        val libDir = out.resolve("lib")
        val libCount = TarArchive.extractLibs(tarball, targetValue.libPrefix, libDir)
        check(libCount > 0) { "No static libraries extracted for ${targetValue.id} from ${tarball.name}" }

        val includeDir = out.resolve("include")
        val includePrefix = if (targetValue == FilamentDesktopTarget.WINDOWS_X64) "include/" else "filament/include/"
        val includeCount = extractIncludeFiles(tarball, includePrefix, includeDir)
        check(includeCount > 0) { "No headers extracted for ${targetValue.id} from ${tarball.name}" }

        stampFile.writeText("$expectedStamp\n")
        logger.lifecycle("[${targetValue.id}] extracted $libCount libraries and $includeCount headers")
    }

    private fun extractIncludeFiles(tarball: java.io.File, prefix: String, outDir: java.io.File): Int {
        outDir.mkdirs()
        val destRoot = outDir.toPath().toAbsolutePath().normalize()
        var count = 0
        TarArchive.forEachFile(tarball) { entry, tar ->
            val name = entry.name.removePrefix("./")
            if (!name.startsWith(prefix)) return@forEachFile
            val relative = name.removePrefix(prefix)
            if (relative.isEmpty()) return@forEachFile
            val targetFile = destRoot.resolve(relative).normalize()
            check(targetFile.startsWith(destRoot)) { "Tar entry escapes include dir: ${entry.name}" }
            targetFile.parent.toFile().mkdirs()
            targetFile.toFile().outputStream().use { output -> tar.copyTo(output) }
            count++
        }
        return count
    }

    private companion object {
        const val STAMP_FILE = ".prebuilt-source"
    }
}

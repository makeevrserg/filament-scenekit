package scenekit.filament

import org.gradle.api.DefaultTask
import org.gradle.api.file.DirectoryProperty
import org.gradle.api.provider.Property
import org.gradle.api.tasks.Input
import org.gradle.api.tasks.Internal
import org.gradle.api.tasks.OutputDirectory
import org.gradle.api.tasks.TaskAction
import java.io.File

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

        out.listFiles()?.forEach(File::deleteRecursively)
        val tarball = fetchFilamentRelease(
            cacheDir = cacheDir.get().asFile,
            version = version,
            asset = targetValue.releaseAsset,
            logger = logger,
        )

        val libDir = out.resolve("lib")
        val libCount = extractTarLibs(
            tarball = tarball,
            prefix = targetValue.libPrefix,
            outDir = libDir,
        )
        check(libCount > 0) { "No static libraries extracted for ${targetValue.id} from ${tarball.name}" }

        val includeDir = out.resolve("include")
        val includePrefix = if (targetValue == FilamentDesktopTarget.WINDOWS_X64) "include/" else "filament/include/"
        includeDir.mkdirs()
        val destRoot = includeDir.toPath().toAbsolutePath().normalize()
        var includeCount = 0
        forEachTarFile(tarball) { entry, tar ->
            val name = entry.name.removePrefix("./")
            if (!name.startsWith(includePrefix)) return@forEachTarFile
            val relative = name.removePrefix(includePrefix)
            if (relative.isEmpty()) return@forEachTarFile
            val targetFile = destRoot.resolve(relative).normalize()
            check(targetFile.startsWith(destRoot)) { "Tar entry escapes include dir: ${entry.name}" }
            targetFile.parent.toFile().mkdirs()
            targetFile.toFile().outputStream().use { output -> tar.copyTo(output) }
            includeCount++
        }
        check(includeCount > 0) { "No headers extracted for ${targetValue.id} from ${tarball.name}" }

        stampFile.writeText("$expectedStamp\n")
        logger.lifecycle("[${targetValue.id}] extracted $libCount libraries and $includeCount headers")
    }

    private companion object {
        const val STAMP_FILE = ".prebuilt-source"
    }
}

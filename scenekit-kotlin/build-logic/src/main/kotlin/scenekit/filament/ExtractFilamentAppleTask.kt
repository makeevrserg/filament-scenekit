package scenekit.filament

import org.gradle.api.DefaultTask
import org.gradle.api.GradleException
import org.gradle.api.file.DirectoryProperty
import org.gradle.api.file.RegularFileProperty
import org.gradle.api.provider.Property
import org.gradle.api.tasks.CacheableTask
import org.gradle.api.tasks.Input
import org.gradle.api.tasks.InputFile
import org.gradle.api.tasks.OutputDirectory
import org.gradle.api.tasks.PathSensitive
import org.gradle.api.tasks.PathSensitivity
import org.gradle.api.tasks.TaskAction
import java.io.File

@CacheableTask
abstract class ExtractFilamentAppleTask : DefaultTask() {
    @get:InputFile
    @get:PathSensitive(PathSensitivity.NONE)
    abstract val archiveFile: RegularFileProperty

    @get:Input
    abstract val target: Property<FilamentAppleTarget>

    @get:OutputDirectory
    abstract val outputDir: DirectoryProperty

    @TaskAction
    fun extract() {
        val targetValue = target.get()
        val out = outputDir.get().asFile
        out.listFiles()?.forEach(File::deleteRecursively)
        val includeRoot = out.resolve(INCLUDE_DIR).toPath().toAbsolutePath().normalize()
        val libDir = out.resolve(LIB_DIR)
        libDir.mkdirs()
        val libraryEntries = targetValue.libraries.associateBy(targetValue::resolveArchiveEntry)
        forEachTarFile(archiveFile.get().asFile) { entry, tar ->
            val name = entry.name.removePrefix("./")
            val library = libraryEntries[name]
            if (library != null) {
                libDir.resolve("lib$library.a").outputStream().use { output -> tar.copyTo(output) }
            } else if (name.startsWith(INCLUDE_PREFIX)) {
                val header = includeRoot.resolve(name.removePrefix(INCLUDE_PREFIX)).normalize()
                check(header.startsWith(includeRoot)) { "Tar entry escapes include dir: ${entry.name}" }
                header.parent.toFile().mkdirs()
                header.toFile().outputStream().use { output -> tar.copyTo(output) }
            }
        }
        val missingLibraries = targetValue.libraries.filterNot { library -> libDir.resolve("lib$library.a").isFile }
        if (missingLibraries.isNotEmpty()) {
            val archiveName = archiveFile.get().asFile.name
            throw GradleException("$archiveName has no ${targetValue.id} slice of $missingLibraries")
        }
    }

    companion object {
        const val INCLUDE_DIR = "include"
        const val LIB_DIR = "lib"
        private const val INCLUDE_PREFIX = "filament/include/"
    }
}

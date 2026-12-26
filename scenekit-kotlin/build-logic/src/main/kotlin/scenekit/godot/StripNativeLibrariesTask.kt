package scenekit.godot

import org.gradle.api.DefaultTask
import org.gradle.api.file.ConfigurableFileCollection
import org.gradle.api.file.DirectoryProperty
import org.gradle.api.file.FileSystemOperations
import org.gradle.api.tasks.CacheableTask
import org.gradle.api.tasks.Classpath
import org.gradle.api.tasks.InputFiles
import org.gradle.api.tasks.OutputDirectory
import org.gradle.api.tasks.TaskAction
import java.io.File
import java.util.zip.ZipEntry
import java.util.zip.ZipFile
import java.util.zip.ZipOutputStream
import javax.inject.Inject

@CacheableTask
abstract class StripNativeLibrariesTask @Inject constructor(
    private val files: FileSystemOperations,
) : DefaultTask() {
    @get:InputFiles
    @get:Classpath
    abstract val jars: ConfigurableFileCollection

    @get:OutputDirectory
    abstract val outputDir: DirectoryProperty

    private fun isNativeLibrary(entry: ZipEntry): Boolean {
        return entry.name.substringAfterLast('.', "") in NATIVE_EXTENSIONS
    }

    private fun stripJar(source: File, target: File) {
        ZipFile(source).use { input ->
            ZipOutputStream(target.outputStream().buffered()).use { output ->
                input.entries()
                    .asSequence()
                    .filterNot { entry -> entry.isDirectory || isNativeLibrary(entry) }
                    .forEach { entry ->
                        output.putNextEntry(ZipEntry(entry.name).apply { time = entry.time })
                        input.getInputStream(entry).use { content -> content.copyTo(output) }
                        output.closeEntry()
                    }
            }
        }
    }

    @TaskAction
    fun strip() {
        val target = outputDir.get().asFile
        files.delete {
            delete(target)
        }
        target.mkdirs()
        jars.forEach { jar -> stripJar(jar, File(target, jar.name)) }
    }

    private companion object {
        val NATIVE_EXTENSIONS = setOf(
            "a",
            "dll",
            "dylib",
            "jnilib",
            "so",
        )
    }
}

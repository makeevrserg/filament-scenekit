package scenekit.godot

import org.gradle.api.DefaultTask
import org.gradle.api.file.DirectoryProperty
import org.gradle.api.file.FileSystemOperations
import org.gradle.api.provider.ListProperty
import org.gradle.api.provider.Property
import org.gradle.api.tasks.Input
import org.gradle.api.tasks.Internal
import org.gradle.api.tasks.OutputDirectory
import org.gradle.api.tasks.TaskAction
import org.gradle.process.ExecOperations
import java.io.File
import javax.inject.Inject

abstract class CreateJavaRuntimeTask @Inject constructor(
    private val exec: ExecOperations,
    private val files: FileSystemOperations,
) : DefaultTask() {
    @get:Internal
    abstract val javaHome: Property<String>

    @get:Input
    abstract val javaRuntimeVersion: Property<String>

    @get:Input
    abstract val modules: ListProperty<String>

    @get:OutputDirectory
    abstract val outputDir: DirectoryProperty

    @TaskAction
    fun create() {
        val target = outputDir.get().asFile
        files.delete {
            delete(target)
        }
        exec.exec {
            commandLine(
                File(javaHome.get(), "bin/jlink").path,
                "--add-modules",
                modules.get().joinToString(","),
                "--output",
                target.path,
                "--strip-java-debug-attributes",
                "--no-header-files",
                "--no-man-pages",
                "--compress",
                "zip-6",
            )
        }
    }
}

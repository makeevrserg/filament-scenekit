package scenekit.filament

import org.gradle.api.DefaultTask
import org.gradle.api.file.ConfigurableFileCollection
import org.gradle.api.file.DirectoryProperty
import org.gradle.api.provider.ListProperty
import org.gradle.api.provider.MapProperty
import org.gradle.api.provider.Property
import org.gradle.api.tasks.Input
import org.gradle.api.tasks.InputFiles
import org.gradle.api.tasks.Internal
import org.gradle.api.tasks.OutputDirectory
import org.gradle.api.tasks.PathSensitive
import org.gradle.api.tasks.PathSensitivity
import org.gradle.api.tasks.TaskAction
import org.gradle.process.ExecOperations
import javax.inject.Inject

abstract class CMakeDesktopBuildTask @Inject constructor(
    private val exec: ExecOperations,
) : DefaultTask() {
    @get:Input
    abstract val cmake: Property<String>

    @get:Input
    abstract val buildType: Property<String>

    @get:Input
    abstract val arguments: ListProperty<String>

    @get:Input
    abstract val targets: ListProperty<String>

    @get:Input
    abstract val environment: MapProperty<String, String>

    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val sources: ConfigurableFileCollection

    @get:Internal
    abstract val sourceDir: DirectoryProperty

    @get:Internal
    abstract val buildDir: DirectoryProperty

    @get:OutputDirectory
    abstract val outputDir: DirectoryProperty

    @TaskAction
    fun build() {
        val buildPath = buildDir.get().asFile.path
        val outputPath = outputDir.get().asFile.invariantSeparatorsPath
        runCmake(
            listOf(
                "-S", sourceDir.get().asFile.path,
                "-B", buildPath,
                "-DCMAKE_BUILD_TYPE=${buildType.get()}",
                "-DFILA_OUTPUT_DIR=$outputPath",
            ) + arguments.get(),
        )
        val jobs = Runtime.getRuntime().availableProcessors().toString()
        runCmake(
            listOf(
                "--build", buildPath,
                "--config", buildType.get(),
                "--parallel", jobs,
                "--target",
            ) + targets.get(),
        )
    }

    private fun runCmake(args: List<String>) {
        exec.exec {
            commandLine(listOf(cmake.get()) + args)
            environment(this@CMakeDesktopBuildTask.environment.get())
        }
    }
}

package scenekit.filament

import org.gradle.api.DefaultTask
import org.gradle.api.file.DirectoryProperty
import org.gradle.api.provider.Property
import org.gradle.api.tasks.Input
import org.gradle.api.tasks.InputDirectory
import org.gradle.api.tasks.OutputDirectory
import org.gradle.api.tasks.PathSensitive
import org.gradle.api.tasks.PathSensitivity
import org.gradle.api.tasks.TaskAction
import org.gradle.process.ExecOperations
import org.gradle.work.DisableCachingByDefault
import java.io.ByteArrayOutputStream
import java.io.File
import javax.inject.Inject

@DisableCachingByDefault(because = "The Xcode toolchain and SDK that compile the shim are not tracked inputs")
abstract class BuildFilamentShimTask
@Inject
constructor(
    private val exec: ExecOperations,
) : DefaultTask() {
    @get:Input
    abstract val target: Property<FilamentAppleTarget>

    @get:InputDirectory
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val sourceDir: DirectoryProperty

    @get:InputDirectory
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val filamentDir: DirectoryProperty

    @get:OutputDirectory
    abstract val outputDir: DirectoryProperty

    private fun runXcrun(vararg arguments: String): String {
        val out = ByteArrayOutputStream()
        exec.exec {
            val command = listOf(
                "xcrun",
                "--sdk",
                target.get().sdk,
            )
            commandLine(command + arguments)
            standardOutput = out
        }
        return out.toString().trim()
    }

    @TaskAction
    fun build() {
        val targetValue = target.get()
        val filament = filamentDir.get().asFile
        val objectDir = temporaryDir.resolve("objects")
        objectDir.deleteRecursively()
        objectDir.mkdirs()
        val sysroot = runXcrun("--show-sdk-path")
        val objects = sourceDir.get().asFile
            .listFiles { file -> file.extension == "mm" }
            .orEmpty()
            .map { source ->
                val objectFile = objectDir.resolve("${source.nameWithoutExtension}.o")
                runXcrun(
                    "clang++",
                    "-target",
                    targetValue.clangTarget,
                    "-isysroot",
                    sysroot,
                    "-std=c++20",
                    "-fobjc-arc",
                    "-fno-rtti",
                    "-O2",
                    "-I${sourceDir.get().asFile.path}",
                    "-I${filament.resolve(ExtractFilamentAppleTask.INCLUDE_DIR).path}",
                    "-c",
                    source.path,
                    "-o",
                    objectFile.path,
                )
                objectFile
            }
        check(objects.isNotEmpty()) { "No .mm sources in ${sourceDir.get().asFile}" }
        val libDir = filament.resolve(ExtractFilamentAppleTask.LIB_DIR)
        val libraries = targetValue.libraries.map { library -> libDir.resolve("lib$library.a") }
        val archive = outputDir.get().asFile.resolve(SHIM_LIBRARY)
        archive.delete()
        runXcrun(
            "libtool",
            "-static",
            "-arch_only",
            "arm64",
            "-o",
            archive.path,
            *objects.plus(libraries).map(File::getPath).toTypedArray(),
        )
    }

    companion object {
        private const val SHIM_LIBRARY = "libscenekit_filament.a"
    }
}

package scenekit.ffi

import org.gradle.api.file.DirectoryProperty
import org.gradle.api.file.FileSystemOperations
import org.gradle.api.provider.Property
import org.gradle.api.tasks.Input
import org.gradle.api.tasks.Internal
import org.gradle.api.tasks.OutputDirectory
import org.gradle.api.tasks.TaskAction
import java.io.File
import javax.inject.Inject

abstract class CargoNdkBuildTask : CargoTask() {
    @get:Inject
    abstract val files: FileSystemOperations

    @get:Internal
    abstract val ndkDirectory: DirectoryProperty

    @get:Input
    abstract val platform: Property<Int>

    @get:OutputDirectory
    abstract val outputDirectory: DirectoryProperty

    @TaskAction
    fun build() {
        val root = workspace.get().asFile
        exec.exec {
            workingDir(root)
            executable(cargo.get())
            args(
                "ndk",
                "-t",
                "arm64-v8a",
                "--platform",
                platform.get().toString(),
                "build",
                "--release",
                "-p",
                "sk-ffi",
            )
            environment("PATH", searchPath.get())
            environment("ANDROID_NDK_HOME", ndkDirectory.get().asFile.path)
        }
        files.sync {
            from(File(root, "target/aarch64-linux-android/release/libsk_ffi.so"))
            into(outputDirectory.dir("arm64-v8a").get().asFile)
        }
    }
}

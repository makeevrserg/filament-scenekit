package scenekit.ffi

import org.gradle.api.file.RegularFileProperty
import org.gradle.api.tasks.OutputFile
import org.gradle.api.tasks.TaskAction

abstract class CargoHostBuildTask : CargoTask() {
    @get:OutputFile
    abstract val library: RegularFileProperty

    @get:OutputFile
    abstract val bindgen: RegularFileProperty

    @TaskAction
    fun build() {
        exec.exec {
            workingDir(workspace.get().asFile)
            executable(cargo.get())
            args(
                "build",
                "--release",
                "-p",
                "sk-ffi",
            )
            environment("PATH", searchPath.get())
        }
    }
}

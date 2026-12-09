import org.gradle.process.ExecOperations
import javax.inject.Inject

plugins {
    alias(libs.plugins.kotlin.multiplatform)
    alias(libs.plugins.android.kmp.library)
    alias(libs.plugins.wire)
    `maven-publish`
}

group = property("scenekit.group").toString()
version = property("scenekit.version").toString()

abstract class CargoTask : DefaultTask() {
    @get:Inject
    abstract val exec: ExecOperations

    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val sources: ConfigurableFileCollection

    @get:Internal
    abstract val workspace: DirectoryProperty

    @get:Input
    abstract val cargo: Property<String>

    @get:Input
    abstract val searchPath: Property<String>
}

abstract class CargoHostBuild : CargoTask() {
    @get:OutputFile
    abstract val library: RegularFileProperty

    @get:OutputFile
    abstract val bindgen: RegularFileProperty

    @TaskAction
    fun build() {
        exec.exec {
            workingDir(workspace.get().asFile)
            executable(cargo.get())
            args("build", "--release", "-p", "sk-ffi")
            environment("PATH", searchPath.get())
        }
    }
}

abstract class CargoNdkBuild : CargoTask() {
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
            args("ndk", "-t", "arm64-v8a", "--platform", platform.get().toString(), "build", "--release", "-p", "sk-ffi")
            environment("PATH", searchPath.get())
            environment("ANDROID_NDK_HOME", ndkDirectory.get().asFile.path)
        }
        files.sync {
            from(File(root, "target/aarch64-linux-android/release/libsk_ffi.so"))
            into(outputDirectory.dir("arm64-v8a").get().asFile)
        }
    }
}

abstract class UniffiKotlin : DefaultTask() {
    @get:Inject
    abstract val exec: ExecOperations

    @get:InputFile
    @get:PathSensitive(PathSensitivity.NONE)
    abstract val library: RegularFileProperty

    @get:InputFile
    @get:PathSensitive(PathSensitivity.NONE)
    abstract val bindgen: RegularFileProperty

    @get:Internal
    abstract val workspace: DirectoryProperty

    @get:OutputDirectory
    abstract val outputDirectory: DirectoryProperty

    @TaskAction
    fun generate() {
        exec.exec {
            workingDir(workspace.get().asFile)
            executable(bindgen.get().asFile.path)
            args(
                "generate",
                "--library", library.get().asFile.path,
                "--language", "kotlin",
                "--no-format",
                "--out-dir", outputDirectory.get().asFile.path,
            )
        }
    }
}

val rustDirectory = layout.projectDirectory.dir("../" + property("scenekit.rust.dir").toString())
val cargoHome = File(providers.systemProperty("user.home").get(), ".cargo/bin")
val cargoPath = File(cargoHome, "cargo").takeIf(File::exists)?.path ?: "cargo"
val toolPath = listOfNotNull(cargoHome.path, providers.environmentVariable("PATH").orNull).joinToString(File.pathSeparator)
val hostLibrary = rustDirectory.file("target/release/" + System.mapLibraryName("sk_ffi"))
val hostOs = providers.systemProperty("os.name").get()
val hostArch = providers.systemProperty("os.arch").get()
val jnaPrefix = when {
    hostOs.startsWith("Mac") -> if (hostArch == "aarch64") "darwin-aarch64" else "darwin-x86-64"
    hostOs.startsWith("Windows") -> "win32-x86-64"
    else -> if (hostArch == "aarch64") "linux-aarch64" else "linux-x86-64"
}

fun CargoTask.rustSources() {
    workspace.set(rustDirectory)
    cargo.set(cargoPath)
    searchPath.set(toolPath)
    sources.from(
        fileTree(rustDirectory) {
            include("Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "proto/**/*.proto")
            include("sk-core/Cargo.toml", "sk-core/src/**/*.rs")
            include("sk-api/Cargo.toml", "sk-api/build.rs", "sk-api/src/**/*.rs")
            include("sk-ffi/Cargo.toml", "sk-ffi/src/**/*.rs")
        },
    )
}

val cargoBuildHost = tasks.register<CargoHostBuild>("cargoBuildHost") {
    rustSources()
    library.set(hostLibrary)
    bindgen.set(rustDirectory.file("target/release/uniffi-bindgen"))
}

val generateUniffiKotlin = tasks.register<UniffiKotlin>("generateUniffiKotlin") {
    library.set(cargoBuildHost.flatMap(CargoHostBuild::library))
    bindgen.set(cargoBuildHost.flatMap(CargoHostBuild::bindgen))
    workspace.set(rustDirectory)
    outputDirectory.set(layout.buildDirectory.dir("generated/uniffi/kotlin"))
}

val packageHostLibrary = tasks.register<Sync>("packageHostLibrary") {
    from(cargoBuildHost.flatMap(CargoHostBuild::library))
    into(layout.buildDirectory.dir("generated/scenekit/desktopResources/" + jnaPrefix))
}

wire {
    sourcePath {
        srcDir(rustDirectory.dir("proto"))
    }
    kotlin {}
}

kotlin {
    androidLibrary {
        namespace = "com.flipperdevices.scenekit.ffi"
        compileSdk = property("scenekit.android.compileSdk").toString().toInt()
        minSdk = property("scenekit.android.minSdk").toString().toInt()
        optimization {
            consumerKeepRules.publish = true
            consumerKeepRules.files.add(project.file("consumer-rules.pro"))
        }
    }
    jvm("desktop")

    applyDefaultHierarchyTemplate {
        common {
            group("jvmShared") {
                withAndroidTarget()
                withJvm()
            }
        }
    }

    sourceSets {
        androidMain.get().dependsOn(getByName("jvmSharedMain"))

        commonMain.dependencies {
            api(libs.wire.runtime)
        }

        val jvmSharedMain by getting
        jvmSharedMain.kotlin.srcDir(generateUniffiKotlin.flatMap(UniffiKotlin::outputDirectory))

        androidMain.dependencies {
            api("net.java.dev.jna:jna:${libs.versions.jna.get()}@aar")
        }

        val desktopMain by getting
        desktopMain.dependencies {
            api(libs.jna)
        }
        desktopMain.resources.srcDir(packageHostLibrary.map { layout.buildDirectory.dir("generated/scenekit/desktopResources").get() })
    }
}

androidComponents {
    val sdk = sdkComponents.sdkDirectory
    val ndk = property("scenekit.ndk.version").toString()
    val minSdkVersion = property("scenekit.android.minSdk").toString().toInt()
    onVariants { variant ->
        val suffix = variant.name.replaceFirstChar(Char::uppercase)
        val cargoTask = tasks.register<CargoNdkBuild>("cargoBuildAndroid$suffix") {
            rustSources()
            ndkDirectory.set(sdk.map { it.dir("ndk/$ndk") })
            platform.set(minSdkVersion)
            outputDirectory.set(layout.buildDirectory.dir("generated/scenekit/jniLibs/$suffix"))
        }
        variant.sources.jniLibs?.addGeneratedSourceDirectory(cargoTask, CargoNdkBuild::outputDirectory)
    }
}

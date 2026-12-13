import scenekit.ffi.CargoHostBuildTask
import scenekit.ffi.CargoNdkBuildTask
import scenekit.ffi.CargoTask
import scenekit.ffi.UniffiKotlinTask
import java.io.File

plugins {
    alias(libs.plugins.kotlin.multiplatform)
    alias(libs.plugins.android.kmp.library)
    alias(libs.plugins.wire)
    id("scenekit-kmp-library")
}

val rustDirectory = layout.projectDirectory.dir("../" + property("scenekit.rust.dir").toString())
val cargoHome = File(providers.systemProperty("user.home").get(), ".cargo/bin")
val cargoPath = File(cargoHome, "cargo").takeIf(File::exists)?.path ?: "cargo"
val toolPath = listOfNotNull(cargoHome.path, providers.environmentVariable("PATH").orNull)
    .joinToString(File.pathSeparator)
val hostLibrary = rustDirectory.file("target/release/" + System.mapLibraryName("sk_ffi"))
val hostOs = providers.systemProperty("os.name").get()
val hostArch = providers.systemProperty("os.arch").get()
val jnaPrefix = when {
    hostOs.startsWith("Mac") -> if (hostArch == "aarch64") "darwin-aarch64" else "darwin-x86-64"
    hostOs.startsWith("Windows") -> "win32-x86-64"
    else -> if (hostArch == "aarch64") "linux-aarch64" else "linux-x86-64"
}

fun CargoTask.configureRustSources() {
    workspace.set(rustDirectory)
    cargo.set(cargoPath)
    searchPath.set(toolPath)
    sources.from(
        fileTree(rustDirectory) {
            include(
                "Cargo.toml",
                "Cargo.lock",
                "rust-toolchain.toml",
                "proto/**/*.proto",
            )
            include("sk-core/Cargo.toml", "sk-core/src/**/*.rs")
            include(
                "sk-api/Cargo.toml",
                "sk-api/build.rs",
                "sk-api/src/**/*.rs",
            )
            include("sk-ffi/Cargo.toml", "sk-ffi/src/**/*.rs")
        },
    )
}

val cargoBuildHost = tasks.register<CargoHostBuildTask>("cargoBuildHost") {
    configureRustSources()
    library.set(hostLibrary)
    bindgen.set(rustDirectory.file("target/release/uniffi-bindgen"))
}

val generateUniffiKotlin = tasks.register<UniffiKotlinTask>("generateUniffiKotlin") {
    library.set(cargoBuildHost.flatMap(CargoHostBuildTask::library))
    bindgen.set(cargoBuildHost.flatMap(CargoHostBuildTask::bindgen))
    workspace.set(rustDirectory)
    outputDirectory.set(layout.buildDirectory.dir("generated/uniffi/kotlin"))
}

val packageHostLibrary = tasks.register<Sync>("packageHostLibrary") {
    from(cargoBuildHost.flatMap(CargoHostBuildTask::library))
    into(layout.buildDirectory.dir("generated/scenekit/desktopResources/" + jnaPrefix))
}

wire {
    sourcePath {
        srcDir(rustDirectory.dir("proto"))
    }
    kotlin {}
}

kotlin {
    android {
        optimization {
            consumerKeepRules.publish = true
            consumerKeepRules.files.add(project.file("consumer-rules.pro"))
        }
    }

    sourceSets {
        commonMain.dependencies {
            api(libs.wire.runtime)
        }

        named("filamentJvmMain") {
            kotlin.srcDir(generateUniffiKotlin.flatMap(UniffiKotlinTask::outputDirectory))
        }

        androidMain.dependencies {
            api(libs.jna.get()) {
                artifact {
                    type = "aar"
                }
            }
        }

        jvmMain {
            dependencies {
                api(libs.jna)
            }
            resources.srcDir(
                packageHostLibrary.map {
                    layout.buildDirectory.dir("generated/scenekit/desktopResources").get()
                },
            )
        }
    }
}

androidComponents {
    val sdk = sdkComponents.sdkDirectory
    val ndk = property("scenekit.ndk.version").toString()
    val minSdkVersion = property("klibs.android.sdk.min").toString().toInt()
    onVariants { variant ->
        val suffix = variant.name.replaceFirstChar(Char::uppercase)
        val cargoTask = tasks.register<CargoNdkBuildTask>("cargoBuildAndroid$suffix") {
            configureRustSources()
            ndkDirectory.set(sdk.map { directory -> directory.dir("ndk/$ndk") })
            platform.set(minSdkVersion)
            outputDirectory.set(layout.buildDirectory.dir("generated/scenekit/jniLibs/$suffix"))
        }
        variant.sources.jniLibs?.addGeneratedSourceDirectory(cargoTask, CargoNdkBuildTask::outputDirectory)
    }
}

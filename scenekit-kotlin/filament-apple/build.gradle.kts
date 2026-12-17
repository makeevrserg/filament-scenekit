import dev.oxikt.gradle.plugin.model.RustHost
import org.jetbrains.kotlin.gradle.tasks.CInteropProcess
import scenekit.filament.BuildFilamentShimTask
import scenekit.filament.ExtractFilamentAppleTask
import scenekit.filament.FetchFilamentReleaseTask
import scenekit.filament.FilamentAppleRelease
import scenekit.filament.FilamentAppleTarget

plugins {
    alias(libs.plugins.kotlin.multiplatform)
    id("scenekit-filament-apple")
}

val shimSourceDir = layout.projectDirectory.dir("src/nativeInterop/cpp")

kotlin {
    explicitApi()

    if (RustHost.Platform.MacOS.isCurrent) {
        val fetchReleases = FilamentAppleRelease.entries.associateWith { release ->
            val taskSuffix = release.name.lowercase().replaceFirstChar(Char::uppercaseChar)
            tasks.register<FetchFilamentReleaseTask>("fetchFilament${taskSuffix}Release") {
                group = "filament"
                description = "Downloads the Filament ${release.asset} release and checks its sha256."
                filamentVersion.set(libs.versions.filament)
                this.release.set(release)
                sha256.set(
                    when (release) {
                        FilamentAppleRelease.IOS -> "faf99a72eb07b68f095d166f39722f7ebcd3ec5d1748e072f4ea5da9900a8f11"
                        FilamentAppleRelease.MAC -> "dd4dd2db2a27b188e22aac7feb39e1dd06091c5131a42cc581cf8e6d8755cc1c"
                    },
                )
                archiveFile.set(layout.buildDirectory.file("filament-apple/archives/filament-${release.asset}.tgz"))
            }
        }

        FilamentAppleTarget.entries.forEach { appleTarget ->
            val target = when (appleTarget) {
                FilamentAppleTarget.IOS_ARM64 -> iosArm64()
                FilamentAppleTarget.IOS_SIMULATOR_ARM64 -> iosSimulatorArm64()
                FilamentAppleTarget.MACOS_ARM64 -> macosArm64()
            }
            val taskSuffix = target.name.replaceFirstChar(Char::uppercaseChar)
            val extractFilament = tasks.register<ExtractFilamentAppleTask>("extractFilament$taskSuffix") {
                group = "filament"
                description = "Extracts the Filament headers and static libraries of ${appleTarget.id}."
                archiveFile.set(fetchReleases.getValue(appleTarget.release).flatMap(FetchFilamentReleaseTask::archiveFile))
                this.target.set(appleTarget)
                outputDir.set(layout.buildDirectory.dir("filament-apple/sdk/${appleTarget.id}"))
            }
            val shimDir = layout.buildDirectory.dir("filament-apple/shim/${appleTarget.id}")
            val buildShim = tasks.register<BuildFilamentShimTask>("buildFilamentShim$taskSuffix") {
                group = "filament"
                description = "Compiles the Filament C shim for ${appleTarget.id} and archives it with Filament."
                this.target.set(appleTarget)
                sourceDir.set(shimSourceDir)
                filamentDir.set(extractFilament.flatMap(ExtractFilamentAppleTask::outputDir))
                outputDir.set(shimDir)
            }
            val filamentInterop = target.compilations.getByName("main").cinterops.create("filament") {
                includeDirs(shimSourceDir)
                extraOpts("-libraryPath", shimDir.get().asFile.path)
            }
            tasks.named<CInteropProcess>(filamentInterop.interopProcessingTaskName) {
                inputs.files(buildShim.flatMap(BuildFilamentShimTask::outputDir))
                    .withPropertyName("filamentShim")
                    .withPathSensitivity(PathSensitivity.RELATIVE)
            }
        }
    }
}

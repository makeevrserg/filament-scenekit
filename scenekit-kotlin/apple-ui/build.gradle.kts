import dev.oxikt.gradle.plugin.model.RustHost
import org.jetbrains.kotlin.gradle.plugin.mpp.apple.XCFramework
import org.jetbrains.kotlin.konan.target.Family

plugins {
    alias(libs.plugins.kotlin.multiplatform)
    id("ru.astrainteractive.gradleplugin.publication")
}

kotlin {
    explicitApi()

    if (RustHost.Platform.MacOS.isCurrent) {
        val xcFramework = XCFramework("SceneKitKMP")
        val appleTargets = listOf(
            iosArm64(),
            iosSimulatorArm64(),
            macosArm64(),
        )
        appleTargets.forEach { target ->
            val minimumOsVersion = if (target.konanTarget.family == Family.OSX) "14.0" else "17.0"
            target.binaries.framework {
                baseName = "SceneKitKMP"
                isStatic = false
                freeCompilerArgs += "-Xoverride-konan-properties=osVersionMin.${target.konanTarget.name}=$minimumOsVersion"
                xcFramework.add(this)
            }
        }
    }

    compilerOptions {
        freeCompilerArgs.add("-Xexpect-actual-classes")
    }

    sourceSets {
        all {
            languageSettings.optIn("kotlinx.cinterop.ExperimentalForeignApi")
            languageSettings.optIn("kotlinx.cinterop.BetaInteropApi")
            languageSettings.optIn("ru.astrainteractive.scenekit.core.annotation.SceneKitPlatformApi")
        }

        if (RustHost.Platform.MacOS.isCurrent) {
            appleMain.dependencies {
                implementation(projects.scenekitCore)
            }
        }
    }
}

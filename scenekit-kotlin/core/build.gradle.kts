import dev.oxikt.gradle.plugin.model.RustHost

plugins {
    alias(libs.plugins.kotlin.multiplatform)
    alias(libs.plugins.android.kmp.library)
    id("scenekit-kmp-library")
}

kotlin {
    explicitApi()
    android {}

    if (RustHost.Platform.MacOS.isCurrent) {
        iosArm64()
        iosSimulatorArm64()
        macosArm64()
    }

    compilerOptions {
        freeCompilerArgs.add("-Xexpect-actual-classes")
    }

    sourceSets {
        commonMain.dependencies {
            api(libs.kotlin.coroutines.core)
            api(libs.okio.core)
            implementation(libs.kotlin.serialization.json)
            implementation(libs.kotlin.atomicfu)
            implementation(projects.scenekitFfi)
        }

        androidMain.dependencies {
            api(libs.okio.assetfilesystem)
            implementation(libs.filament.android)
            implementation(libs.filament.utils.android)
            implementation(libs.jna.get()) {
                artifact {
                    type = "aar"
                }
            }
        }

        jvmMain.dependencies {
            implementation(projects.scenekitJvmNative)
            implementation(libs.jna)
        }
    }
}

plugins {
    alias(libs.plugins.kotlin.multiplatform)
    alias(libs.plugins.android.kmp.library)
    `maven-publish`
}

group = property("scenekit.group").toString()
version = property("scenekit.version").toString()

kotlin {
    explicitApi()

    androidLibrary {
        namespace = "com.flipperdevices.scenekit.core"
        compileSdk = property("scenekit.android.compileSdk").toString().toInt()
        minSdk = property("scenekit.android.minSdk").toString().toInt()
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

    compilerOptions {
        freeCompilerArgs.add("-Xexpect-actual-classes")
    }

    sourceSets {
        androidMain.get().dependsOn(getByName("jvmSharedMain"))

        commonMain.dependencies {
            api(libs.kotlin.coroutines.core)
            api(libs.okio)
            implementation(libs.kotlin.serialization.json)
            implementation(projects.scenekitFfi)
        }

        androidMain.dependencies {
            api(libs.okio.assetfilesystem)
            implementation(libs.filament.android)
            implementation(libs.filament.utils.android)
        }

        val desktopMain by getting
        desktopMain.dependencies {
            implementation(libs.tridekit.multiplatform)
        }
    }
}

plugins {
    alias(libs.plugins.kotlin.multiplatform)
    alias(libs.plugins.android.kmp.library)
    alias(libs.plugins.compose.multiplatform)
    alias(libs.plugins.compose.compiler)
    `maven-publish`
}

group = property("scenekit.group").toString()
version = property("scenekit.version").toString()

kotlin {
    explicitApi()

    androidLibrary {
        namespace = "com.flipperdevices.scenekit.compose"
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

    sourceSets {
        androidMain.get().dependsOn(getByName("jvmSharedMain"))

        commonMain.dependencies {
            api(projects.scenekitCore)
            implementation(libs.compose.runtime)
            implementation(libs.compose.foundation)
            implementation(libs.compose.ui)
        }
    }
}

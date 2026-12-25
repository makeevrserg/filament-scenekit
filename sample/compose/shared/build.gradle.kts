import org.jetbrains.kotlin.gradle.ExperimentalKotlinGradlePluginApi

plugins {
    alias(libs.plugins.kotlin.multiplatform)
    alias(libs.plugins.kotlin.serialization)
    alias(libs.plugins.compose.multiplatform)
    alias(libs.plugins.compose.compiler)
    alias(libs.plugins.android.kmp.library)
    id("ru.astrainteractive.gradleplugin.java.version")
    id("ru.astrainteractive.gradleplugin.android.sdk")
    id("ru.astrainteractive.gradleplugin.android.namespace")
}

compose.resources {
    packageOfResClass = "ru.astrainteractive.scenekit.sample.compose.shared.resources"
    publicResClass = false
}

kotlin {
    jvm()
    android {}

    @OptIn(ExperimentalKotlinGradlePluginApi::class)
    applyDefaultHierarchyTemplate {
        common {
            group("filamentJvm") {
                withAndroidTarget()
                withJvm()
            }
        }
    }

    sourceSets {
        androidMain.configure {
            dependsOn(getByName("filamentJvmMain"))
        }

        commonMain.dependencies {
            api(libs.compose.runtime)
            api(libs.compose.ui)
            api(libs.decompose.core)
            api(libs.okio.core)
            implementation(libs.compose.components.resources)
            implementation(libs.compose.foundation)
            implementation(libs.compose.material3)
            implementation(libs.decompose.compose)
            implementation(libs.kotlin.coroutines.core)
            implementation(libs.kotlin.serialization.json)
            implementation(projects.scenekitCompose)
        }
    }
}

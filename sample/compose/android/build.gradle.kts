import ru.astrainteractive.gradleplugin.property.util.requireProjectInfo

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.compose.compiler)
    id("ru.astrainteractive.gradleplugin.java.version")
    id("ru.astrainteractive.gradleplugin.android.sdk")
    id("ru.astrainteractive.gradleplugin.android.java")
    id("ru.astrainteractive.gradleplugin.android.apk.name")
}

android {
    namespace = "${requireProjectInfo.group}.sample.compose.android"

    defaultConfig {
        applicationId = "${requireProjectInfo.group}.sample.compose.android"
        versionCode = 1
        versionName = requireProjectInfo.versionString
    }

    androidResources {
        noCompress += "sks"
    }

    buildFeatures {
        compose = true
    }
}

dependencies {
    implementation(libs.androidx.activity.compose)
    implementation(libs.compose.foundation)
    implementation(libs.compose.runtime)
    implementation(libs.compose.ui)
    implementation(libs.decompose.core)
    implementation(libs.okio.assetfilesystem)
    implementation(projects.sample.compose.shared)
}

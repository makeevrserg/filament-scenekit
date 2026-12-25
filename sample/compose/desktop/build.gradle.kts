plugins {
    alias(libs.plugins.kotlin.jvm)
    alias(libs.plugins.compose.multiplatform)
    alias(libs.plugins.compose.compiler)
    id("ru.astrainteractive.gradleplugin.java.version")
}

dependencies {
    implementation(compose.desktop.currentOs)
    implementation(libs.compose.foundation)
    implementation(libs.compose.runtime)
    implementation(libs.compose.ui)
    implementation(libs.decompose.compose)
    implementation(libs.decompose.core)
    implementation(libs.kotlin.coroutines.swing)
    implementation(libs.okio.core)
    implementation(projects.sample.compose.shared)
}

compose.desktop {
    application {
        mainClass = "ru.astrainteractive.scenekit.sample.compose.desktop.MainKt"
    }
}

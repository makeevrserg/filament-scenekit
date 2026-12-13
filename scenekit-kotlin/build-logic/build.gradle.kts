plugins {
    `kotlin-dsl`
}

dependencies {
    compileOnly(libs.gradle.kotlin)
    compileOnly(libs.gradle.android)
    implementation(libs.commons.compress)
    implementation(libs.klibs.gradleplugin.convention)
}

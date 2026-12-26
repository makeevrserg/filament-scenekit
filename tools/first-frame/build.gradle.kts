plugins {
    alias(libs.plugins.kotlin.jvm)
    application
    id("ru.astrainteractive.gradleplugin.java.version")
}

dependencies {
    implementation(libs.kotlin.coroutines.core)
    implementation(libs.okio.core)
    implementation(projects.scenekitCore)
}

application {
    mainClass = "ru.astrainteractive.scenekit.tools.firstframe.MainKt"
    applicationDefaultJvmArgs = listOf("-Djava.awt.headless=true", "--enable-native-access=ALL-UNNAMED")
}

tasks.named<JavaExec>("run") {
    workingDir = file(providers.systemProperty("user.dir").get())
}

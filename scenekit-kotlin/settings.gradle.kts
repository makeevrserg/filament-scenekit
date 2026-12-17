pluginManagement {
    includeBuild("build-logic")
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositories {
        google()
        mavenCentral()
    }
}

enableFeaturePreview("TYPESAFE_PROJECT_ACCESSORS")

rootProject.name = "scenekit-kotlin"

include(":scenekit-ffi")
project(":scenekit-ffi").projectDir = file("ffi")

include(":scenekit-jvm-native")
project(":scenekit-jvm-native").projectDir = file("jvm-native/desktop")

listOf("macos-arm64", "linux-x64", "linux-arm64", "windows-x64").forEach { targetId ->
    val path = ":scenekit-jvm-native-runtime-$targetId"
    include(path)
    project(path).projectDir = file("jvm-native/runtime-$targetId")
}

include(":scenekit-filament-apple")
project(":scenekit-filament-apple").projectDir = file("filament-apple")

include(":scenekit-core")
project(":scenekit-core").projectDir = file("core")

include(":scenekit-compose")
project(":scenekit-compose").projectDir = file("compose")

include(":scenekit-apple-ui")
project(":scenekit-apple-ui").projectDir = file("apple-ui")

pluginManagement {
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

include(":scenekit-core")
project(":scenekit-core").projectDir = file("core")

include(":scenekit-compose")
project(":scenekit-compose").projectDir = file("compose")

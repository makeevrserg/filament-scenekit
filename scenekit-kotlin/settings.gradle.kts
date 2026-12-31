pluginManagement {
    includeBuild("build-logic")
    repositories {
        google()
        mavenCentral()
        maven("https://reposilite.astrainteractive.ru/releases") {
            content {
                includeGroupAndSubgroups("ru.astrainteractive")
            }
        }
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositories {
        mavenLocal {
            content {
                includeGroup("ru.astrainteractive.filament")
            }
        }
        google()
        mavenCentral()
        maven("https://reposilite.astrainteractive.ru/releases") {
            content {
                includeGroupAndSubgroups("ru.astrainteractive")
            }
        }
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

include(":scenekit-core")
project(":scenekit-core").projectDir = file("core")

include(":scenekit-compose")
project(":scenekit-compose").projectDir = file("compose")

include(":scenekit-godot")
project(":scenekit-godot").projectDir = file("godot")

include(":sample")
project(":sample").projectDir = file("../sample")

include(":sample:compose")
project(":sample:compose").projectDir = file("../sample/compose")

listOf("android", "desktop", "shared").forEach { unit ->
    val path = ":sample:compose:$unit"
    include(path)
    project(path).projectDir = file("../sample/compose/$unit")
}

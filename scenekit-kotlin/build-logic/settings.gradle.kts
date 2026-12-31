dependencyResolutionManagement {
    repositories {
        gradlePluginPortal()
        mavenCentral()
        maven("https://reposilite.astrainteractive.ru/releases") {
            content {
                includeGroupAndSubgroups("ru.astrainteractive")
            }
        }
        google()
    }
    versionCatalogs {
        create("libs") {
            from(files("../gradle/libs.versions.toml"))
        }
    }
}

rootProject.name = "build-logic"

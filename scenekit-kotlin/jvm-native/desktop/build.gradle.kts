/*
 * Variant selection and POM deduplication adapted from Filament KMP (https://github.com/Erkko68/filament-kmp),
 * desktop/build.gradle.kts, licensed under the Apache License, Version 2.0.
 * Modified for scenekit-jvm-native and ru.astrainteractive.gradleplugin.
 */
import org.gradle.api.attributes.Attribute
import org.gradle.api.component.AdhocComponentWithVariants
import org.gradle.jvm.tasks.Jar
import org.gradle.nativeplatform.MachineArchitecture
import org.gradle.nativeplatform.OperatingSystemFamily
import scenekit.filament.CMakeDesktopBuildTask
import scenekit.filament.CheckOsFloorTask
import scenekit.filament.DESKTOP_LIB_NAME
import scenekit.filament.FetchFilamentPrebuiltsTask
import scenekit.filament.FetchFilamentSourcesTask
import scenekit.filament.FilamentDesktopTarget
import scenekit.filament.resolveCmakeExecutable

plugins {
    id("scenekit-filament-desktop")
    alias(libs.plugins.kotlin.jvm)
}

dependencies {
    compileOnly(libs.androidx.annotation)
}

val legalDir = rootProject.layout.projectDirectory.dir("jvm-native")
tasks.named<Jar>("jar") {
    from(listOf(legalDir.file("LICENSE-APACHE-2.0"), legalDir.file("NOTICE"))) {
        into("META-INF")
    }
}

// Upstream google/filament Java sources contain Doxygen tags (@note, HTML4 summary) that fail JDK doclint.
tasks.withType<Javadoc>().configureEach {
    (options as StandardJavadocDocletOptions).addStringOption("Xdoclint:none", "-quiet")
}

val hostTarget = FilamentDesktopTarget.resolveHost()
val filamentVer = libs.versions.filament
val archiveCache = rootProject.layout.projectDirectory.dir(".gradle/filament-prebuilts-cache")

val fetchFilamentPrebuilts = tasks.register<FetchFilamentPrebuiltsTask>("fetchFilamentPrebuilts") {
    group = "filament"
    description = "Downloads official Filament prebuilt static libraries and headers for ${hostTarget.id}."
    filamentVersion.set(filamentVer)
    target.set(hostTarget)
    outputDir.set(layout.buildDirectory.dir("filament-prebuilts/${hostTarget.id}"))
    cacheDir.set(archiveCache)
}

val fetchFilamentSources = tasks.register<FetchFilamentSourcesTask>("fetchFilamentSources") {
    group = "filament"
    description = "Extracts official Filament Java, KTX1Loader, and JNI C++ sources."
    filamentVersion.set(filamentVer)
    javaDir.set(layout.buildDirectory.dir("generated/filament/java"))
    kotlinDir.set(layout.buildDirectory.dir("generated/filament/kotlin"))
    nativeSourceDir.set(layout.buildDirectory.dir("generated/filament/native"))
    cacheDir.set(archiveCache)
}

sourceSets.named("main") {
    java.srcDir(fetchFilamentSources.flatMap(FetchFilamentSourcesTask::javaDir))
    kotlin.srcDir(fetchFilamentSources.flatMap(FetchFilamentSourcesTask::kotlinDir))
}

val cmakeBuild = tasks.register<CMakeDesktopBuildTask>("cmakeBuild") {
    group = "filament"
    description = "Builds $DESKTOP_LIB_NAME for ${hostTarget.id}."
    cmake.set(resolveCmakeExecutable(rootProject.projectDir))
    buildType.set(if (providers.gradleProperty("filament.debug").orNull == "true") "Debug" else "Release")
    sourceDir.set(layout.projectDirectory)
    buildDir.set(layout.buildDirectory.dir("cmake/${hostTarget.id}"))
    outputDir.set(layout.buildDirectory.dir("filament-jni/${hostTarget.id}"))
    targets.add(DESKTOP_LIB_NAME)
    arguments.addAll(
        "-DFILAMENT_PLATFORM=${hostTarget.cmakePlatform}",
        "-DJNI_HOME=${System.getProperty("java.home").replace('\\', '/')}",
    )
    arguments.add(
        fetchFilamentPrebuilts.flatMap(FetchFilamentPrebuiltsTask::outputDir)
            .map { dir -> "-DFILAMENT_LIB_DIR=${dir.dir("lib").asFile.invariantSeparatorsPath}" },
    )
    arguments.add(
        fetchFilamentPrebuilts.flatMap(FetchFilamentPrebuiltsTask::outputDir)
            .map { dir -> "-DFILAMENT_INCLUDE_DIR=${dir.dir("include").asFile.invariantSeparatorsPath}" },
    )
    arguments.add(
        fetchFilamentSources.flatMap(FetchFilamentSourcesTask::nativeSourceDir)
            .map { dir -> "-DFILAMENT_SRC_DIR=${dir.asFile.invariantSeparatorsPath}" },
    )
    arguments.addAll(hostTarget.buildToolchainArguments())
    sources.from(
        layout.projectDirectory.file("CMakeLists.txt"),
        layout.projectDirectory.dir("src/main/cpp"),
        fetchFilamentPrebuilts.flatMap(FetchFilamentPrebuiltsTask::outputDir),
        fetchFilamentSources.flatMap(FetchFilamentSourcesTask::nativeSourceDir),
    )
    dependsOn(fetchFilamentPrebuilts, fetchFilamentSources)
}

val checkOsFloor = tasks.register<CheckOsFloorTask>("checkOsFloor") {
    group = "verification"
    description = "Verifies that $DESKTOP_LIB_NAME meets its minimum OS and CRT floor."
    target.set(hostTarget)
    libraryDir.set(cmakeBuild.flatMap(CMakeDesktopBuildTask::outputDir))
    cmakeBuildDir.set(cmakeBuild.flatMap(CMakeDesktopBuildTask::buildDir))
}
tasks.named("check") {
    dependsOn(checkOsFloor)
}

configurations.consumable("hostNatives")
artifacts.add("hostNatives", cmakeBuild.flatMap(CMakeDesktopBuildTask::outputDir)) {
    builtBy(cmakeBuild)
}

val allRuntimes = configurations.dependencyScope("allRuntimes")
configurations.named("runtimeElements") {
    extendsFrom(allRuntimes.get())
}
dependencies {
    FilamentDesktopTarget.entries.forEach { target ->
        allRuntimes(project(":scenekit-jvm-native-runtime-${target.id}"))
    }
}

val javaComponent = components["java"] as AdhocComponentWithVariants
FilamentDesktopTarget.entries.forEach { target ->
    val runtimeScope = configurations.dependencyScope("runtime-${target.id}Dependencies")
    dependencies {
        runtimeScope(project(":scenekit-jvm-native-runtime-${target.id}"))
    }
    val variant = configurations.consumable("runtime-${target.id}") {
        extendsFrom(configurations["implementation"], configurations["runtimeOnly"], runtimeScope.get())
        attributes {
            attribute(OperatingSystemFamily.OPERATING_SYSTEM_ATTRIBUTE, objects.named(target.osFamily))
            attribute(MachineArchitecture.ARCHITECTURE_ATTRIBUTE, objects.named(target.machineArchitecture))
        }
    }
    artifacts.add(variant.name, tasks.named("jar"))
    javaComponent.addVariantsFromConfiguration(variant.get()) {
        mapToMavenScope("runtime")
    }
}

afterEvaluate {
    val sourceAttributes = configurations["runtimeElements"].attributes
    FilamentDesktopTarget.entries.forEach { target ->
        configurations["runtime-${target.id}"].attributes {
            sourceAttributes.keySet().forEach { key ->
                @Suppress("UNCHECKED_CAST")
                val typedKey = key as Attribute<Any>
                if (getAttribute(typedKey) == null) {
                    attribute(typedKey, sourceAttributes.getAttribute(typedKey)!!)
                }
            }
        }
    }
}

publishing {
    publications.withType<MavenPublication>().configureEach {
        pom.withXml {
            val deps = asElement().getElementsByTagName("dependency")
            val seen = mutableSetOf<String>()
            (0 until deps.length)
                .map(deps::item)
                .filter { node ->
                    val children = node.childNodes
                    val artifactId = (0 until children.length)
                        .map(children::item)
                        .firstOrNull { child -> child.nodeName == "artifactId" }
                        ?.textContent
                        ?: return@filter false
                    !seen.add(artifactId)
                }
                .forEach { duplicate -> duplicate.parentNode.removeChild(duplicate) }
        }
    }
}

/*
 * Adapted from Filament KMP (https://github.com/Erkko68/filament-kmp),
 * build-logic/src/main/kotlin/filament-desktop-runtime.gradle.kts,
 * licensed under the Apache License, Version 2.0.
 * Modified for scenekit-jvm-native runtime packaging and ru.astrainteractive.gradleplugin publication.
 */
import org.gradle.api.file.DuplicatesStrategy
import org.gradle.api.publish.maven.tasks.AbstractPublishToMaven
import org.gradle.api.publish.maven.tasks.PublishToMavenLocal
import org.gradle.jvm.tasks.Jar
import scenekit.filament.FilamentDesktopTarget
import java.io.File
import java.security.MessageDigest
import java.util.zip.ZipFile

plugins {
    `java-library`
    `maven-publish`
}

pluginManager.apply("ru.astrainteractive.gradleplugin.java.version")
pluginManager.apply("ru.astrainteractive.gradleplugin.java.utf8")
pluginManager.apply("ru.astrainteractive.gradleplugin.publication")

val targetId = project.name.removePrefix("scenekit-jvm-native-runtime-")
val target = FilamentDesktopTarget.resolveById(targetId)

val hostNativesDependencies = configurations.dependencyScope("hostNativesDependencies")
val hostNatives = configurations.resolvable("hostNatives") {
    extendsFrom(hostNativesDependencies.get())
}

dependencies {
    if (target == FilamentDesktopTarget.resolveHost()) {
        add(hostNativesDependencies.name, project(path = ":scenekit-jvm-native", configuration = "hostNatives"))
    }
}

val prebuiltArtifactsDir = providers.gradleProperty("filamentArtifactsDir")
    .orNull
    ?.let { dir -> rootProject.file(dir).resolve(target.id) }

val stageNatives = tasks.register<Sync>("stageNatives") {
    into(layout.buildDirectory.dir("natives"))
    duplicatesStrategy = DuplicatesStrategy.EXCLUDE
    from(listOfNotNull(hostNatives, prebuiltArtifactsDir)) {
        include("*.dylib", "*.so", "*.dll")
        into("natives/${target.id}")
    }
    doLast {
        destinationDir.walkTopDown()
            .filter { file -> file.isFile && file.extension in setOf("dylib", "so", "dll") }
            .forEach { lib ->
                val digest = MessageDigest.getInstance("SHA-256").digest(lib.readBytes())
                File(lib.path + ".sha256").writeText(digest.joinToString("") { byte -> "%02x".format(byte) })
            }
    }
}

val legalDir = rootProject.layout.projectDirectory.dir("jvm-native")
tasks.named<Jar>("jar") {
    from(stageNatives)
    from(listOf(legalDir.file("LICENSE-APACHE-2.0"), legalDir.file("NOTICE"))) {
        into("META-INF")
    }
}

val jarArchive = tasks.named<Jar>("jar").flatMap(Jar::getArchiveFile)
val isHostTarget = target == FilamentDesktopTarget.resolveHost()
tasks.withType<AbstractPublishToMaven>().configureEach {
    val isRemotePublish = this !is PublishToMavenLocal
    if (!isRemotePublish && !isHostTarget) return@configureEach
    val archive = jarArchive
    val id = target.id
    doFirst {
        ZipFile(archive.get().asFile).use { zip ->
            val hasNative = zip.entries().asSequence().any { entry ->
                entry.name.startsWith("natives/$id/") && !entry.isDirectory
            }
            check(hasNative) {
                "Refusing to publish an empty $id runtime jar: pass -PfilamentArtifactsDir=<dir> with $id natives."
            }
        }
    }
}

import org.gradle.nativeplatform.MachineArchitecture
import org.gradle.nativeplatform.OperatingSystemFamily
import scenekit.filament.FilamentDesktopTarget
import scenekit.godot.CreateJavaRuntimeTask
import scenekit.godot.StripNativeLibrariesTask
import scenekit.godot.resolveJnaPlatform

plugins {
    alias(libs.plugins.kotlin.jvm)
    id("scenekit-godot-renderer")
}

val hostNativesDependencies = configurations.dependencyScope("hostNativesDependencies")
val hostNatives = configurations.resolvable("hostNatives") {
    extendsFrom(hostNativesDependencies.get())
}

dependencies {
    implementation(libs.kotlin.coroutines.core)
    implementation(libs.okio.core)
    implementation(projects.scenekitCore)
    add(hostNativesDependencies.name, project(path = ":scenekit-jvm-native", configuration = "hostNatives"))
}

val hostTarget = FilamentDesktopTarget.resolveHost()
val jnaPlatform = resolveJnaPlatform(hostTarget)
val runtimeJars = configurations.named("runtimeClasspath") {
    attributes {
        attribute(OperatingSystemFamily.OPERATING_SYSTEM_ATTRIBUTE, objects.named(hostTarget.osFamily))
        attribute(MachineArchitecture.ARCHITECTURE_ATTRIBUTE, objects.named(hostTarget.machineArchitecture))
    }
}

val createJavaRuntime = tasks.register<CreateJavaRuntimeTask>("createJavaRuntime") {
    group = "godot"
    description = "Links the Java runtime the Godot plugin carries, from the JDK that runs this build."
    javaHome.set(System.getProperty("java.home"))
    javaRuntimeVersion.set(System.getProperty("java.runtime.version"))
    modules.addAll(
        "java.base",
        "java.desktop",
        "java.logging",
        "jdk.unsupported",
    )
    outputDir.set(layout.buildDirectory.dir("java-runtime"))
}

val stripNativeLibraries = tasks.register<StripNativeLibrariesTask>("stripNativeLibraries") {
    group = "godot"
    description = "Copies the jars of the renderer without the native libraries inside them."
    jars.from(tasks.named("jar"))
    jars.from(runtimeJars.map { files -> files.filter { jar -> !jar.name.startsWith("scenekit-jvm-native-runtime-") } })
    outputDir.set(layout.buildDirectory.dir("jars"))
}

tasks.register<Sync>("stageRenderer") {
    group = "godot"
    description = "Collects the Java runtime, jars and native libraries the Godot plugin loads."
    dependsOn(runtimeJars)
    into(layout.buildDirectory.dir("renderer"))
    from(createJavaRuntime) {
        into("runtime")
        filesMatching("legal/**") {
            permissions { unix("rw-r--r--") }
        }
    }
    from(stripNativeLibraries) {
        into("jars")
    }
    from(hostNatives) {
        include("*.dylib", "*.so", "*.dll")
        into("natives")
    }
    from({ runtimeJars.get().map(::zipTree) }) {
        include("$jnaPlatform/*", "com/sun/jna/$jnaPlatform/*")
        eachFile { path = "natives/$name" }
        includeEmptyDirs = false
    }
    from({ runtimeJars.get().filter { jar -> jar.name.startsWith("jna-") }.map(::zipTree) }) {
        include("META-INF/AL2.0", "META-INF/LGPL2.1", "META-INF/LICENSE")
        eachFile { path = "licenses/jna/$name" }
        includeEmptyDirs = false
    }
    from(layout.projectDirectory) {
        include("LICENSE-MPL-2.0", "NOTICE")
        into("licenses")
    }
    from(rootProject.layout.projectDirectory.file("jvm-native/LICENSE-APACHE-2.0")) {
        into("licenses")
    }
    from(rootProject.layout.projectDirectory.file("jvm-native/NOTICE")) {
        into("licenses/filament")
    }
}

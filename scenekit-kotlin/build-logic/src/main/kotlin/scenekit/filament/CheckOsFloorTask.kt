/*
 * Adapted from Filament KMP (https://github.com/Erkko68/filament-kmp),
 * build-logic/src/main/kotlin/buildlogic/platform/CheckOsFloorTask.kt,
 * licensed under the Apache License, Version 2.0.
 * Modified for scenekit-jvm-native target naming and library layout.
 */
package scenekit.filament

import org.gradle.api.DefaultTask
import org.gradle.api.GradleException
import org.gradle.api.file.DirectoryProperty
import org.gradle.api.provider.Property
import org.gradle.api.tasks.Input
import org.gradle.api.tasks.InputDirectory
import org.gradle.api.tasks.Internal
import org.gradle.api.tasks.PathSensitive
import org.gradle.api.tasks.PathSensitivity
import org.gradle.api.tasks.TaskAction
import org.gradle.process.ExecOperations
import java.io.ByteArrayOutputStream
import java.io.File
import javax.inject.Inject

abstract class CheckOsFloorTask @Inject constructor(
    private val exec: ExecOperations,
) : DefaultTask() {
    @get:Input
    abstract val target: Property<FilamentDesktopTarget>

    @get:InputDirectory
    @get:PathSensitive(PathSensitivity.NAME_ONLY)
    abstract val libraryDir: DirectoryProperty

    @get:Internal
    abstract val cmakeBuildDir: DirectoryProperty

    private fun runTool(vararg command: String): String {
        val out = ByteArrayOutputStream()
        exec.exec {
            commandLine(*command)
            standardOutput = out
        }
        return out.toString()
    }

    private fun checkLinux(lib: File): List<String> {
        val out = runTool(
            "readelf",
            "-d",
            "-V",
            "-W",
            lib.path,
        )
        val needed = Regex("""\(NEEDED\).*\[(.+)]""")
            .findAll(out)
            .map { match -> match.groupValues[1] }
            .toList()
        val glibc = Regex("""Name: GLIBC_([\d.]+)""")
            .findAll(out)
            .map { match -> match.groupValues[1] }
            .distinct()
            .toList()
        val unknownLibs = needed
            .filterNot { name -> LINUX_SYSTEM_LIBS.any(name::startsWith) }
            .map { name -> "needs $name, not part of a base install" }
        val newerGlibc = glibc
            .filter { version -> isNewerVersion(version, LINUX_MIN_GLIBC) }
            .map { version -> "needs GLIBC_$version, above the $LINUX_MIN_GLIBC floor" }
        return unknownLibs + newerGlibc
    }

    private fun checkMacos(lib: File): List<String> {
        val buildOut = runTool(
            "vtool",
            "-show-build",
            lib.path,
        )
        val minos = Regex("""minos (\S+)""")
            .find(buildOut)
            ?.groupValues
            ?.get(1)
            ?: return listOf("has no LC_BUILD_VERSION")
        val deps = runTool(
            "otool",
            "-L",
            lib.path,
        )
            .lines()
            .drop(2)
            .map { line -> line.trim().substringBefore(" (") }
            .filter(String::isNotEmpty)
        val minosIssue = minos
            .takeIf { version -> isNewerVersion(version, MACOS_DEPLOYMENT_TARGET) }
            ?.let { version -> "needs macOS $version, above the $MACOS_DEPLOYMENT_TARGET floor" }
        val depIssues = deps
            .filterNot { dep -> dep.startsWith("/usr/lib/") || dep.startsWith("/System/Library/") }
            .map { dep -> "needs $dep, not part of macOS" }
        return listOfNotNull(minosIssue) + depIssues
    }

    private fun checkWindows(lib: File): List<String> {
        val cache = cmakeBuildDir.get().file("CMakeCache.txt").asFile.readLines()
        val linker = cache.first { line -> line.startsWith("CMAKE_LINKER:") }.substringAfter('=')
        val dumpOut = runTool(
            linker,
            "/dump",
            "/dependents",
            lib.path,
        )
        val dlls = Regex("""^\s+(\S+\.dll)\s*$""", setOf(RegexOption.MULTILINE, RegexOption.IGNORE_CASE))
            .findAll(dumpOut)
            .map { match -> match.groupValues[1] }
        return dlls
            .filter(CRT_DLL::containsMatchIn)
            .map { dll -> "needs $dll; link the CRT statically (/MT)" }
            .toList()
    }

    @TaskAction
    fun check() {
        val lib = libraryDir.get().asFile.listFiles()
            ?.singleOrNull { file -> file.extension in LIB_EXTENSIONS && file.name.contains(DESKTOP_LIB_NAME) }
            ?: throw GradleException("Expected $DESKTOP_LIB_NAME library in ${libraryDir.get().asFile}")

        val problems = when (target.get().cmakePlatform) {
            "linux" -> checkLinux(lib)
            "macos" -> checkMacos(lib)
            "windows" -> checkWindows(lib)
            else -> error("Unsupported desktop target: ${target.get()}")
        }
        if (problems.isNotEmpty()) {
            val details = problems.joinToString("\n") { issue -> "  - $issue" }
            throw GradleException("${lib.name} breaks its OS floor:\n$details")
        }
    }

    private companion object {
        val LIB_EXTENSIONS = setOf(
            "so",
            "dylib",
            "dll",
        )
        val LINUX_SYSTEM_LIBS = listOf(
            "ld-linux",
            "libc.so",
            "libm.so",
            "libdl.so",
            "libpthread.so",
            "librt.so",
            "libgcc_s.so",
            "libGL.so",
        )
        val CRT_DLL = Regex("""^(vcruntime|msvcp|ucrtbase|api-ms-win-crt|concrt|vcomp)""", RegexOption.IGNORE_CASE)

        fun isNewerVersion(version: String, floor: String): Boolean {
            val a = version.split('.').map(String::toInt)
            val b = floor.split('.').map(String::toInt)
            val maxParts = maxOf(a.size, b.size)
            val diff = (0 until maxParts)
                .map { index -> a.getOrElse(index) { 0 } - b.getOrElse(index) { 0 } }
                .firstOrNull { delta -> delta != 0 }
            return diff != null && diff > 0
        }
    }
}

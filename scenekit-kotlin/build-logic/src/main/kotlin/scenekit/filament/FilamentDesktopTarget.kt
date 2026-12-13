package scenekit.filament

import org.gradle.nativeplatform.MachineArchitecture
import org.gradle.nativeplatform.OperatingSystemFamily
import java.io.File
import java.util.Properties

const val MACOS_DEPLOYMENT_TARGET = "11.0"
const val LINUX_MIN_GLIBC = "2.38"
const val DESKTOP_LIB_NAME = "filament-desktop-jni"

enum class FilamentDesktopTarget(
    val id: String,
    val releaseAsset: String,
    val libPrefix: String,
    val osFamily: String,
    val machineArchitecture: String,
) {
    MACOS_ARM64("macos-arm64", "mac", "filament/lib/arm64", OperatingSystemFamily.MACOS, MachineArchitecture.ARM64),
    LINUX_X64("linux-x64", "linux", "filament/lib/x86_64", OperatingSystemFamily.LINUX, MachineArchitecture.X86_64),
    LINUX_ARM64("linux-arm64", "arm-linux", "filament/lib/aarch64", OperatingSystemFamily.LINUX, MachineArchitecture.ARM64),
    WINDOWS_X64("windows-x64", "windows", "lib/x86_64/mt", OperatingSystemFamily.WINDOWS, MachineArchitecture.X86_64),
    ;

    val cmakePlatform: String
        get() = id.substringBefore('-')

    fun toolchainArguments(): List<String> = when (this) {
        MACOS_ARM64 -> listOf(
            "-DCMAKE_OSX_SYSROOT=macosx",
            "-DCMAKE_OSX_ARCHITECTURES=arm64",
            "-DCMAKE_OSX_DEPLOYMENT_TARGET=$MACOS_DEPLOYMENT_TARGET",
        )
        LINUX_X64, LINUX_ARM64 -> listOf(
            "-DCMAKE_C_COMPILER=clang",
            "-DCMAKE_CXX_COMPILER=clang++",
        )
        WINDOWS_X64 -> emptyList()
    }

    companion object {
        fun byId(id: String): FilamentDesktopTarget = entries.first { target -> target.id == id }

        fun host(): FilamentDesktopTarget {
            val platform = resolveHostPlatform()
            val arch = resolveHostArch()
            val id = "$platform-$arch"
            return entries.firstOrNull { target -> target.id == id }
                ?: error("Unsupported Filament desktop host: $id (supported: ${entries.map(FilamentDesktopTarget::id)})")
        }
    }
}

internal fun resolveHostPlatform(): String {
    val os = System.getProperty("os.name").orEmpty()
    return when {
        os.startsWith("Mac", ignoreCase = true) || os.contains("Darwin", ignoreCase = true) -> "macos"
        os.startsWith("Windows", ignoreCase = true) -> "windows"
        else -> "linux"
    }
}

internal fun resolveHostArch(): String {
    val arch = System.getProperty("os.arch").orEmpty().lowercase()
    return when {
        arch.contains("aarch64") || arch.contains("arm64") -> "arm64"
        arch == "x64" || arch.contains("amd64") || arch.contains("x86_64") -> "x64"
        else -> error("Unsupported host arch: $arch")
    }
}

fun resolveCmakeExecutable(rootDir: File): String {
    val exeName = if (resolveHostPlatform() == "windows") "cmake.exe" else "cmake"
    val fixedCandidates = listOf("/opt/homebrew/bin/$exeName", "/usr/local/bin/$exeName")
    fixedCandidates.firstOrNull { path -> File(path).canExecute() }?.let { return it }

    val pathCandidates = System.getenv("PATH").orEmpty()
        .split(File.pathSeparator)
        .map { dir -> File(dir, exeName) }
    pathCandidates.firstOrNull(File::canExecute)?.let { return it.path }

    val sdkDir = resolveAndroidSdkDir(rootDir)
    val sdkCmakeRoot = sdkDir?.let { File(it, "cmake") }
    if (sdkCmakeRoot != null && sdkCmakeRoot.isDirectory) {
        val newest = sdkCmakeRoot.listFiles(File::isDirectory)
            ?.sortedByDescending(File::getName)
            ?.map { dir -> File(dir, "bin/$exeName") }
            ?.firstOrNull(File::canExecute)
        if (newest != null) return newest.path
    }
    return exeName
}

private fun resolveAndroidSdkDir(rootDir: File): File? {
    val localProps = File(rootDir, "local.properties")
    if (localProps.isFile) {
        val props = Properties().apply { localProps.inputStream().use(::load) }
        props.getProperty("sdk.dir")?.takeIf(String::isNotBlank)?.let { return File(it) }
    }
    val env = System.getenv("ANDROID_HOME") ?: System.getenv("ANDROID_SDK_ROOT")
    return env?.takeIf(String::isNotBlank)?.let(::File)
}

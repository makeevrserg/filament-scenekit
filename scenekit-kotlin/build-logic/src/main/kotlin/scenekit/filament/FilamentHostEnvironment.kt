package scenekit.filament

import java.io.File
import java.util.Properties

const val MACOS_DEPLOYMENT_TARGET = "11.0"
const val LINUX_MIN_GLIBC = "2.38"
const val DESKTOP_LIB_NAME = "filament-desktop-jni"

internal fun resolveHostPlatform(): String {
    val os = System.getProperty("os.name").orEmpty()
    val isMac = os.startsWith("Mac", ignoreCase = true) || os.contains("Darwin", ignoreCase = true)
    return when {
        isMac -> "macos"
        os.startsWith("Windows", ignoreCase = true) -> "windows"
        else -> "linux"
    }
}

internal fun resolveHostArch(): String {
    val arch = System.getProperty("os.arch").orEmpty().lowercase()
    val isArm64 = arch.contains("aarch64") || arch.contains("arm64")
    val isX64 = arch == "x64" || arch.contains("amd64") || arch.contains("x86_64")
    return when {
        isArm64 -> "arm64"
        isX64 -> "x64"
        else -> error("Unsupported host arch: $arch")
    }
}

fun resolveCmakeExecutable(rootDir: File): String {
    val exeName = if (resolveHostPlatform() == "windows") "cmake.exe" else "cmake"
    val fixedCandidates = listOf("/opt/homebrew/bin/$exeName", "/usr/local/bin/$exeName")
    val fixedPath = fixedCandidates.firstOrNull { path -> File(path).canExecute() }
    if (fixedPath != null) return fixedPath

    val pathExecutable = System.getenv("PATH")
        .orEmpty()
        .split(File.pathSeparator)
        .map { dir -> File(dir, exeName) }
        .firstOrNull(File::canExecute)
    if (pathExecutable != null) return pathExecutable.path

    val localProps = File(rootDir, "local.properties")
    val sdkFromProps = if (localProps.isFile) {
        val props = Properties()
        localProps.inputStream().use(props::load)
        props.getProperty("sdk.dir")
            ?.takeIf(String::isNotBlank)
            ?.let(::File)
    } else {
        null
    }
    val sdkFromEnv = (System.getenv("ANDROID_HOME") ?: System.getenv("ANDROID_SDK_ROOT"))
        ?.takeIf(String::isNotBlank)
        ?.let(::File)
    val sdkCmakeRoot = (sdkFromProps ?: sdkFromEnv)?.let { sdkDir -> File(sdkDir, "cmake") }
    if (sdkCmakeRoot != null && sdkCmakeRoot.isDirectory) {
        val newest = sdkCmakeRoot.listFiles(File::isDirectory)
            ?.sortedByDescending(File::getName)
            ?.map { dir -> File(dir, "bin/$exeName") }
            ?.firstOrNull(File::canExecute)
        if (newest != null) return newest.path
    }
    return exeName
}

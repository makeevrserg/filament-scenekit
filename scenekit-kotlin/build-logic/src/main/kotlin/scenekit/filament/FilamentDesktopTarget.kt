package scenekit.filament

import org.gradle.nativeplatform.MachineArchitecture
import org.gradle.nativeplatform.OperatingSystemFamily

enum class FilamentDesktopTarget(
    val id: String,
    val releaseAsset: String,
    val libPrefix: String,
    val osFamily: String,
    val machineArchitecture: String,
) {
    MACOS_ARM64(
        id = "macos-arm64",
        releaseAsset = "mac",
        libPrefix = "filament/lib/arm64",
        osFamily = OperatingSystemFamily.MACOS,
        machineArchitecture = MachineArchitecture.ARM64,
    ),
    LINUX_X64(
        id = "linux-x64",
        releaseAsset = "linux",
        libPrefix = "filament/lib/x86_64",
        osFamily = OperatingSystemFamily.LINUX,
        machineArchitecture = MachineArchitecture.X86_64,
    ),
    LINUX_ARM64(
        id = "linux-arm64",
        releaseAsset = "arm-linux",
        libPrefix = "filament/lib/aarch64",
        osFamily = OperatingSystemFamily.LINUX,
        machineArchitecture = MachineArchitecture.ARM64,
    ),
    WINDOWS_X64(
        id = "windows-x64",
        releaseAsset = "windows",
        libPrefix = "lib/x86_64/mt",
        osFamily = OperatingSystemFamily.WINDOWS,
        machineArchitecture = MachineArchitecture.X86_64,
    ),
    ;

    val cmakePlatform: String
        get() = id.substringBefore('-')

    fun buildToolchainArguments(): List<String> {
        return when (this) {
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
    }

    companion object {
        fun resolveById(id: String): FilamentDesktopTarget = entries.first { target -> target.id == id }

        fun resolveHost(): FilamentDesktopTarget {
            val id = "${resolveHostPlatform()}-${resolveHostArch()}"
            val supported = entries.map(FilamentDesktopTarget::id)
            return entries.firstOrNull { target -> target.id == id }
                ?: error("Unsupported Filament desktop host: $id (supported: $supported)")
        }
    }
}

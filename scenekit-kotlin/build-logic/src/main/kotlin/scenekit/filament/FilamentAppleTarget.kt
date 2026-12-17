package scenekit.filament

enum class FilamentAppleTarget(
    val id: String,
    val release: FilamentAppleRelease,
    val sdk: String,
    val clangTarget: String,
    private val platformLibraries: List<String>,
) {
    IOS_ARM64(
        id = "ios-arm64",
        release = FilamentAppleRelease.IOS,
        sdk = "iphoneos",
        clangTarget = "arm64-apple-ios11.0",
        platformLibraries = emptyList(),
    ),
    IOS_SIMULATOR_ARM64(
        id = "ios-simulator-arm64",
        release = FilamentAppleRelease.IOS,
        sdk = "iphonesimulator",
        clangTarget = "arm64-apple-ios14.0-simulator",
        platformLibraries = emptyList(),
    ),
    MACOS_ARM64(
        id = "macos-arm64",
        release = FilamentAppleRelease.MAC,
        sdk = "macosx",
        clangTarget = "arm64-apple-macos11.0",
        platformLibraries = listOf("bluegl", "bluevk"),
    ),
    ;

    val libraries: List<String>
        get() = COMMON_LIBRARIES + platformLibraries

    fun resolveArchiveEntry(library: String): String {
        return when (this) {
            IOS_ARM64 -> "filament/lib/lib$library.xcframework/ios-arm64/lib$library.a"
            IOS_SIMULATOR_ARM64 -> "filament/lib/lib$library.xcframework/ios-arm64_x86_64-simulator/lib$library.a"
            MACOS_ARM64 -> "filament/lib/arm64/lib$library.a"
        }
    }

    companion object {
        private val COMMON_LIBRARIES = listOf(
            "filament",
            "backend",
            "utils",
            "filabridge",
            "filaflat",
            "geometry",
            "ibl-lite",
            "ktxreader",
            "image",
            "basis_transcoder",
            "zstd",
            "abseil",
            "perfetto",
            "smol-v",
        )
    }
}

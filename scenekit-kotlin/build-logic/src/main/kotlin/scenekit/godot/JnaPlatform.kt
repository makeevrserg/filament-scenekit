package scenekit.godot

import scenekit.filament.FilamentDesktopTarget

fun resolveJnaPlatform(target: FilamentDesktopTarget): String {
    return when (target) {
        FilamentDesktopTarget.MACOS_ARM64 -> "darwin-aarch64"
        FilamentDesktopTarget.LINUX_X64 -> "linux-x86-64"
        FilamentDesktopTarget.LINUX_ARM64 -> "linux-aarch64"
        FilamentDesktopTarget.WINDOWS_X64 -> "win32-x86-64"
    }
}

package com.flipperdevices.scenekit.core.filament

import studio.tride.kit.TrideKitScene

internal actual fun ensureFilamentNatives() {
    check(TrideKitScene.buildInfo.version.isNotEmpty())
}

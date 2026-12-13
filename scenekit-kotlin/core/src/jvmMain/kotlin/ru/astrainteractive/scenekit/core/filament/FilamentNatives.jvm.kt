package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Filament

internal actual fun ensureFilamentNatives() {
    Filament.init()
}

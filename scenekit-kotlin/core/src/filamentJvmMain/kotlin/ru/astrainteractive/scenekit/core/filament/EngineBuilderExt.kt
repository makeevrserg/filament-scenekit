package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine
import ru.astrainteractive.scenekit.core.model.SceneBackend

internal expect fun Engine.Builder.applyPlatformBackend(backend: SceneBackend): Engine.Builder

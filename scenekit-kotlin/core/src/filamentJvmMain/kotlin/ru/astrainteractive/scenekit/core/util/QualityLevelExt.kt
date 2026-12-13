package ru.astrainteractive.scenekit.core.util

import com.google.android.filament.View
import sceneapi.v1.QualityLevel

internal fun QualityLevel.toFilamentQuality(): View.QualityLevel {
    return when (this) {
        QualityLevel.QUALITY_LEVEL_LOW -> View.QualityLevel.LOW
        QualityLevel.QUALITY_LEVEL_MEDIUM -> View.QualityLevel.MEDIUM
        QualityLevel.QUALITY_LEVEL_HIGH -> View.QualityLevel.HIGH
        QualityLevel.QUALITY_LEVEL_ULTRA -> View.QualityLevel.ULTRA
    }
}

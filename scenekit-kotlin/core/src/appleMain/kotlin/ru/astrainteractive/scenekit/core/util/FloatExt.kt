package ru.astrainteractive.scenekit.core.util

internal fun Float?.orUnset(): Float = this ?: Float.NaN

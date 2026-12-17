package ru.astrainteractive.scenekit.core.util

private const val UNSET_INT = Int.MIN_VALUE

internal fun Int?.orUnset(): Int = this ?: UNSET_INT

package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

internal fun <T> List<T>.replaceAt(slot: Int, value: T): List<T> {
    return mapIndexed { index, current -> if (index == slot) value else current }
}

package ru.astrainteractive.scenekit.core.util

private const val UNSET_FLAG: Byte = -1

internal fun Boolean?.toFlag(): Byte {
    return when (this) {
        null -> UNSET_FLAG
        true -> 1
        false -> 0
    }
}

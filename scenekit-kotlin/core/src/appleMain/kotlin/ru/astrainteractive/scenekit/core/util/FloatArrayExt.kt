package ru.astrainteractive.scenekit.core.util

import kotlinx.cinterop.addressOf
import kotlinx.cinterop.usePinned
import platform.posix.memcpy

internal fun FloatArray.toByteArray(): ByteArray {
    val out = ByteArray(size * Float.SIZE_BYTES)
    if (isEmpty()) return out
    out.usePinned { target ->
        usePinned { source ->
            memcpy(
                target.addressOf(0),
                source.addressOf(0),
                out.size.toULong(),
            )
        }
    }
    return out
}

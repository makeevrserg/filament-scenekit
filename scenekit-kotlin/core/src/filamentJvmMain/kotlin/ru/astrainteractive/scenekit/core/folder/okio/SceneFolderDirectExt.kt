package ru.astrainteractive.scenekit.core.folder.okio

import okio.Buffer
import java.nio.ByteBuffer
import java.nio.ByteOrder

internal fun SceneFolder.readDirectOrNull(relative: String): ByteBuffer? {
    return readOrNull(relative) {
        val staged = Buffer()
        readAll(staged)
        val out = ByteBuffer.allocateDirect(staged.size.toInt()).order(ByteOrder.nativeOrder())
        while (out.hasRemaining()) staged.read(out)
        out.flip()
        out
    }
}

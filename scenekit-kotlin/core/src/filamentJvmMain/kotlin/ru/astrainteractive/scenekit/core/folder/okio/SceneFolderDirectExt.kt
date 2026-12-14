package ru.astrainteractive.scenekit.core.folder.okio

import okio.Buffer
import java.nio.ByteBuffer
import java.nio.ByteOrder

internal fun SceneFolder.readDirectOrNull(relative: String): ByteBuffer? {
    val archive = bundleArchive
    if (archive != null) {
        return archive.readSlice(relative) { bytes, offset, length ->
            val out = ByteBuffer.allocateDirect(length).order(ByteOrder.nativeOrder())
            out.put(
                bytes,
                offset,
                length,
            )
            out.flip()
            out
        }
    }
    return readOrNull(relative) {
        val staged = Buffer()
        readAll(staged)
        val out = ByteBuffer.allocateDirect(staged.size.toInt()).order(ByteOrder.nativeOrder())
        while (out.hasRemaining()) staged.read(out)
        out.flip()
        out
    }
}

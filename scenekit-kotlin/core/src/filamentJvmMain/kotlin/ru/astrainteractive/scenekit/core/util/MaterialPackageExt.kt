package ru.astrainteractive.scenekit.core.util

import ru.astrainteractive.scenekit.core.material.model.MaterialFault
import ru.astrainteractive.scenekit.core.model.SceneBackend
import java.nio.ByteBuffer
import java.nio.ByteOrder

private const val MATERIAL_VERSION = 83
private const val CHUNK_HEADER_SIZE = Long.SIZE_BYTES + Int.SIZE_BYTES
private const val VERSION_CHUNK = "MAT_VERS"
private const val TEXT_DICTIONARY_CHUNK = "DIC_TEXT"

private fun ByteBuffer.readChunkName(): String {
    return ByteArray(Long.SIZE_BYTES).also(::get)
        .reversedArray()
        .decodeToString()
}

private fun hasBackendShaders(chunks: Set<String>, backend: SceneBackend): Boolean {
    return when (backend) {
        SceneBackend.Metal -> {
            chunks.containsAll(listOf("MAT_METL", TEXT_DICTIONARY_CHUNK)) ||
                chunks.containsAll(listOf("MAT_MLIB", "DIC_MLIB"))
        }
        SceneBackend.OpenGl -> {
            TEXT_DICTIONARY_CHUNK in chunks && ("MAT_GLSL" in chunks || "MAT_ESS1" in chunks)
        }
        is SceneBackend.Vulkan -> chunks.containsAll(listOf("MAT_SPIR", "DIC_SPIR"))
    }
}

internal fun ByteBuffer.findMaterialFault(backend: SceneBackend): MaterialFault? {
    val source = duplicate().order(ByteOrder.LITTLE_ENDIAN)
    val chunks = HashSet<String>()
    var version = 0
    do {
        if (source.remaining() < CHUNK_HEADER_SIZE) return MaterialFault.DAMAGED
        val name = source.readChunkName()
        val size = source.getInt()
        if (size !in 0..source.remaining()) return MaterialFault.DAMAGED
        if (name == VERSION_CHUNK && size >= Int.SIZE_BYTES) version = source.getInt(source.position())
        chunks += name
        source.position(source.position() + size)
    } while (source.hasRemaining())
    if (version != MATERIAL_VERSION) return MaterialFault.OTHER_VERSION
    return if (hasBackendShaders(chunks, backend)) null else MaterialFault.BACKEND_MISSING
}

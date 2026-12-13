package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine
import com.google.android.filament.VertexBuffer
import java.nio.Buffer
import java.nio.ByteBuffer

internal fun buildMeshVertexBuffer(
    engine: Engine,
    vertexCount: Int,
    includeFlowAttribute: Boolean,
): VertexBuffer {
    val builder = VertexBuffer.Builder()
        .bufferCount(if (includeFlowAttribute) 5 else 4)
        .vertexCount(vertexCount)
        .attribute(
            VertexBuffer.VertexAttribute.POSITION,
            0,
            VertexBuffer.AttributeType.FLOAT3,
            0,
            0,
        )
        .attribute(
            VertexBuffer.VertexAttribute.TANGENTS,
            1,
            VertexBuffer.AttributeType.SHORT4,
            0,
            0,
        )
        .normalized(VertexBuffer.VertexAttribute.TANGENTS)
        .attribute(
            VertexBuffer.VertexAttribute.COLOR,
            2,
            VertexBuffer.AttributeType.UBYTE4,
            0,
            0,
        )
        .normalized(VertexBuffer.VertexAttribute.COLOR)
        .attribute(
            VertexBuffer.VertexAttribute.UV0,
            3,
            VertexBuffer.AttributeType.FLOAT2,
            0,
            0,
        )
    if (includeFlowAttribute) {
        builder.attribute(
            VertexBuffer.VertexAttribute.CUSTOM0,
            4,
            VertexBuffer.AttributeType.FLOAT4,
            0,
            0,
        )
    }
    return builder.build(engine)
}

internal fun uploadMeshVertexBuffers(
    engine: Engine,
    vertices: VertexBuffer,
    positions: Buffer,
    quats: ByteBuffer,
    colors: ByteBuffer,
    uvs: Buffer,
) {
    vertices.setBufferAt(
        engine,
        0,
        positions,
    )
    vertices.setBufferAt(
        engine,
        1,
        quats,
    )
    vertices.setBufferAt(
        engine,
        2,
        colors,
    )
    vertices.setBufferAt(
        engine,
        3,
        uvs,
    )
}

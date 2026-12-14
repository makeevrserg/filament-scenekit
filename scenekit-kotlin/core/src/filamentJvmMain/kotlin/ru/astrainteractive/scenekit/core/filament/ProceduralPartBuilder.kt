package ru.astrainteractive.scenekit.core.filament

import ru.astrainteractive.scenekit.core.geometry.model.PartData
import ru.astrainteractive.scenekit.core.manifest.model.RenderOptions
import ru.astrainteractive.scenekit.core.manifest.util.isFlipV
import ru.astrainteractive.scenekit.core.manifest.util.isSphereFullRings
import ru.astrainteractive.scenekit.core.util.buildFilamentBox
import ru.astrainteractive.scenekit.core.util.computeSurfaceOrientation
import ru.astrainteractive.scenekit.core.util.toDirectByteBuffer
import ru.astrainteractive.scenekit.core.util.toLittleEndianFloatArray
import ru.astrainteractive.scenekit.core.util.toLittleEndianIntArray
import sceneapi.v1.ProceduralDesc
import uniffi.sk_ffi.planeMesh
import uniffi.sk_ffi.sphereMesh

private const val MIN_SPHERE_SEGMENTS = 3
private const val MIN_SPHERE_RINGS = 2
private const val QUAT_BYTES = 4 * Short.SIZE_BYTES

internal fun buildProceduralPart(spec: ProceduralDesc, options: RenderOptions): PreparedPart? {
    val sphere = spec.sphere
    val plane = spec.plane
    val mesh = when {
        sphere != null -> {
            val segments = sphere.segments.coerceAtLeast(MIN_SPHERE_SEGMENTS)
            val rings = if (options.isSphereFullRings) segments else segments.div(2).coerceAtLeast(MIN_SPHERE_RINGS)
            sphereMesh(
                sphere.radius,
                segments.toUInt(),
                rings.toUInt(),
                options.isFlipV,
            )
        }
        plane != null -> planeMesh(
            plane.width,
            plane.depth,
            plane.segments_x.coerceAtLeast(1).toUInt(),
            plane.segments_y.coerceAtLeast(1).toUInt(),
            plane.orientation,
            options.isFlipV,
        )
        else -> return null
    }
    val count = mesh.vertexCount.toInt()
    if (count == 0 || mesh.indices.isEmpty()) return null
    val positions = mesh.positions.toDirectByteBuffer()
    val uvs = mesh.uvs.toDirectByteBuffer()
    val indices = mesh.indices.toDirectByteBuffer().asIntBuffer()
    val quats = if (mesh.tangents.size == count * QUAT_BYTES) {
        mesh.tangents.toDirectByteBuffer()
    } else {
        computeSurfaceOrientation(
            count = count,
            positions = positions.asFloatBuffer(),
            normals = mesh.normals.toDirectByteBuffer().asFloatBuffer(),
            uvs = uvs.asFloatBuffer(),
            tangents = null,
            indices = indices,
        )
    }
    val buffers = GpuBuffers(
        count = count,
        positions = positions,
        quats = quats,
        colors = mesh.colors.toDirectByteBuffer(),
        uvs = uvs,
        indices = indices,
        box = buildFilamentBox(mesh.bounds.toFloatArray()),
    )
    val data = PartData(
        positionValues = lazy { mesh.positions.toLittleEndianFloatArray() },
        normalValues = lazy { mesh.normals.toLittleEndianFloatArray() },
        uvValues = lazy { mesh.uvs.toLittleEndianFloatArray() },
        indexValues = lazy { mesh.indices.toLittleEndianIntArray() },
    )
    return PreparedPart(
        buffers = buffers,
        materialId = spec.material,
        data = data,
    )
}

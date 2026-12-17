package ru.astrainteractive.scenekit.core.util

import ru.astrainteractive.scenekit.core.geometry.model.MeshStreams
import ru.astrainteractive.scenekit.core.geometry.model.PreparedPart
import sceneapi.v1.ProceduralDesc
import uniffi.sk_ffi.MeshData
import uniffi.sk_ffi.planeMesh
import uniffi.sk_ffi.sphereMesh

private const val MINIMUM_SPHERE_SEGMENTS = 3
private const val MINIMUM_SPHERE_RINGS = 2
private const val RINGS_PER_SEGMENT = 2

internal fun buildProceduralPart(spec: ProceduralDesc): PreparedPart? {
    val sphere = spec.sphere
    val plane = spec.plane
    val mesh: MeshData = when {
        sphere != null -> {
            val segments = maxOf(sphere.segments, MINIMUM_SPHERE_SEGMENTS)
            sphereMesh(
                radius = sphere.radius,
                longitudeSegments = segments.toUInt(),
                latitudeSegments = maxOf(segments / RINGS_PER_SEGMENT, MINIMUM_SPHERE_RINGS).toUInt(),
                flipV = false,
            )
        }

        plane != null -> planeMesh(
            width = plane.width,
            depth = plane.depth,
            segmentsX = maxOf(plane.segments_x, 1).toUInt(),
            segmentsY = maxOf(plane.segments_y, 1).toUInt(),
            orientation = plane.orientation,
            flipV = false,
        )

        else -> return null
    }
    val count = mesh.vertexCount.toInt()
    if (count <= 0 || mesh.indices.isEmpty()) return null
    val streams = MeshStreams(
        positions = mesh.positions.toFloatArray(),
        normals = mesh.normals.toFloatArray(),
        uvs = mesh.uvs.toFloatArray(),
        colors = FloatArray(0),
        tangents = FloatArray(0),
        indices = mesh.indices.toIntArray(),
    )
    return PreparedPart(
        count = count,
        positions = mesh.positions,
        quats = streams.computeOrientation(),
        colors = mesh.colors,
        uvs = mesh.uvs,
        indices = streams.indices,
        box = computeBox(mesh.bounds),
        materialId = spec.material,
    )
}

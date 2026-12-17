@file:Suppress("FunctionNaming")

package uniffi.sk_ffi

import kotlin.test.Test
import kotlin.test.assertEquals

class SphereMeshTest {
    @Test
    fun GIVEN_sphere_with_8_by_4_segments_WHEN_mesh_is_built_THEN_mesh_has_45_vertices_with_12_position_bytes_each() {
        val mesh = sphereMesh(radius = 1f, longitudeSegments = 8u, latitudeSegments = 4u, flipV = false)

        assertEquals(VERTEX_COUNT, mesh.vertexCount.toInt())
        assertEquals(VERTEX_COUNT * BYTES_PER_POSITION, mesh.positions.size)
    }

    companion object {
        private const val VERTEX_COUNT = 45
        private const val BYTES_PER_POSITION = 12
    }
}

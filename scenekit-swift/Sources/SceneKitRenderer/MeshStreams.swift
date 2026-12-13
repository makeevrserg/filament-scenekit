import Foundation
import SceneKitFilament

internal struct MeshStreams {
    internal var positions: [Float]
    internal var normals: [Float] = []
    internal var uvs: [Float] = []
    internal var colors: [Float] = []
    internal var tangents: [Float] = []
    internal var indices: [UInt32]

    internal var vertexCount: Int { positions.count / VertexLayout.positionComponents }

    internal func orientation() -> Data {
        MeshMath.orientation(positions: positions, normals: normals, uvs: uvs, tangents: tangents, indices: indices)
    }

    internal func uploadVertices(
        engine: OpaquePointer,
        buffer: OpaquePointer,
        quats: Data,
        uvBytes: [UInt8],
        flowBytes: [UInt8]
    ) {
        func set(_ slot: UInt32, _ bytes: UnsafeRawBufferPointer) {
            skf_vertex_buffer_set(engine, buffer, slot, bytes.baseAddress, bytes.count)
        }
        positions.withUnsafeBytes { set(VertexLayout.positionSlot, $0) }
        quats.withUnsafeBytes { set(VertexLayout.orientationSlot, $0) }
        if uvBytes.count >= vertexCount * VertexLayout.uvBytes {
            uvBytes.withUnsafeBytes { set(VertexLayout.uvSlot, $0) }
        } else {
            [Float](repeating: 0, count: vertexCount * VertexLayout.uvComponents).withUnsafeBytes { raw in
                set(VertexLayout.uvSlot, raw)
            }
        }
        if flowBytes.count == vertexCount * VertexLayout.flowBytes {
            flowBytes.withUnsafeBytes { set(VertexLayout.flowSlot, $0) }
        } else {
            [Float](repeating: 0, count: vertexCount * VertexLayout.flowComponents).withUnsafeBytes { raw in
                set(VertexLayout.flowSlot, raw)
            }
        }
    }
}

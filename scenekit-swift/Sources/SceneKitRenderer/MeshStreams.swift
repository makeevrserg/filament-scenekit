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
        positions positionBytes: UnsafeRawBufferPointer,
        uvBytes: UnsafeRawBufferPointer,
        flow: UnsafeRawBufferPointer
    ) {
        func set(_ slot: UInt32, _ bytes: UnsafeRawBufferPointer) {
            skf_vertex_buffer_set(engine, buffer, slot, bytes.baseAddress, bytes.count)
        }
        set(VertexLayout.positionSlot, positionBytes)
        orientation().withUnsafeBytes { set(VertexLayout.orientationSlot, $0) }
        if uvBytes.count >= vertexCount * VertexLayout.uvBytes {
            set(VertexLayout.uvSlot, uvBytes)
        } else {
            [Float](repeating: 0, count: vertexCount * VertexLayout.uvComponents).withUnsafeBytes { raw in
                set(VertexLayout.uvSlot, raw)
            }
        }
        if flow.count == vertexCount * VertexLayout.flowBytes {
            set(VertexLayout.flowSlot, flow)
        } else {
            [Float](repeating: 0, count: vertexCount * VertexLayout.flowComponents).withUnsafeBytes { raw in
                set(VertexLayout.flowSlot, raw)
            }
        }
    }
}

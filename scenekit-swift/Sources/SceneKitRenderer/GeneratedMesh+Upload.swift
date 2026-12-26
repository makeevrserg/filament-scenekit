import Foundation
import SceneKitCore
import SceneKitFilament

extension GeneratedMesh {
    internal func finishNow() {
        guard let captured = unfinished else {
            return
        }
        generation &+= 1
        finish(captured, captured.streams.orientation())
    }

    internal func finish(_ captured: Captured, _ quats: Data) {
        unfinished = nil
        guard let vertexBuffer = vertices, let indexBuffer = indices else {
            return
        }
        captured.streams.uploadVertices(
            engine: engine,
            buffer: vertexBuffer,
            quats: quats,
            uvBytes: captured.uvBytes,
            flowBytes: captured.flowBytes
        )
        captured.streams.indices.withUnsafeBufferPointer { buffer in
            skf_index_buffer_set(engine, indexBuffer, buffer.baseAddress, buffer.count)
        }
        for (index, group) in captured.groups.enumerated() {
            let drawn: Int = captured.wanted[index] != nil ? Int(group.indexCount) : 0
            skf_renderable_set_geometry(engine, entity, index, vertexBuffer, indexBuffer, Int(group.indexStart), drawn)
        }
        updateBounds(captured.streams.positions)
        hasContent = true
    }

    internal func updateBounds(_ positions: [Float]) {
        let bounds: [Float] = positions.withUnsafeBufferPointer(MeshMath.boundingBox)
        let box: SKFBox = MeshMath.box(
            lower: SIMD3(bounds.prefix(VertexLayout.positionComponents)),
            upper: SIMD3(bounds.suffix(VertexLayout.positionComponents)),
            minimumHalfExtent: 0
        )
        skf_renderable_set_box(engine, entity, box)
    }
}

import Foundation
import SceneKitCore
import SceneKitFilament

internal final class GeometryFactory {
    private static let minimumSphereSegments: UInt32 = 3
    private static let minimumSphereRings: UInt32 = 2
    private static let ringsPerSegment: UInt32 = 2

    private let engine: OpaquePointer
    private let folder: SceneFolder
    private var files: [String: Data] = [:]
    private var created: [GeometryPart] = []

    internal init(engine: OpaquePointer, folder: SceneFolder) {
        self.engine = engine
        self.folder = folder
    }

    internal func build(_ block: Sceneapi_V1_DatablockDesc) -> DatablockGeometry? {
        let parts: [GeometryPart] = prepareParts(block).map(createPart)
        if parts.isEmpty {
            return nil
        }
        created += parts
        return DatablockGeometry(parts: parts, procedural: block.hasProcedural)
    }

    internal func finishPreparing() {
        files.removeAll()
    }

    internal func reshape(_ part: GeometryPart, positions: [Float], normals: [Float]) {
        let data: PartData = part.data
        guard positions.count / VertexLayout.positionComponents
            == data.positions.count / VertexLayout.positionComponents
        else {
            return
        }
        let quats: Data = MeshMath.orientation(
            positions: positions,
            normals: normals.count == positions.count ? normals : [],
            uvs: data.uvs,
            tangents: [],
            indices: data.indices
        )
        positions.withUnsafeBytes { raw in
            skf_vertex_buffer_set(engine, part.vertices, VertexLayout.positionSlot, raw.baseAddress, raw.count)
        }
        quats.withUnsafeBytes { raw in
            skf_vertex_buffer_set(engine, part.vertices, VertexLayout.orientationSlot, raw.baseAddress, raw.count)
        }
    }

    internal func close() {
        for part in created {
            skf_vertex_buffer_destroy(engine, part.vertices)
            skf_index_buffer_destroy(engine, part.indices)
        }
        created.removeAll()
    }

    private func prepareParts(_ block: Sceneapi_V1_DatablockDesc) -> [PreparedPart] {
        if block.hasProcedural {
            return [proceduralPart(block.procedural)].compactMap(\.self)
        }
        return block.primitives.primitives.compactMap(importedPart)
    }

    private func proceduralPart(_ spec: Sceneapi_V1_ProceduralDesc) -> PreparedPart? {
        let mesh: MeshData
        switch spec.shape {
        case let .sphere(sphere)?:
            let segments: UInt32 = max(sphere.segments, Self.minimumSphereSegments)
            mesh = sphereMesh(
                radius: sphere.radius,
                longitudeSegments: segments,
                latitudeSegments: max(segments / Self.ringsPerSegment, Self.minimumSphereRings),
                flipV: false
            )

        case let .plane(plane)?:
            mesh = planeMesh(
                width: plane.width,
                depth: plane.depth,
                segmentsX: max(plane.segmentsX, 1),
                segmentsY: max(plane.segmentsY, 1),
                orientation: plane.orientation,
                flipV: false
            )

        case nil:
            return nil
        }
        let count: Int = .init(mesh.vertexCount)
        guard count > 0, !mesh.indices.isEmpty else {
            return nil
        }
        let streams: MeshStreams = .init(
            positions: mesh.positions.floats(),
            normals: mesh.normals.floats(),
            uvs: mesh.uvs.floats(),
            indices: mesh.indices.uint32s()
        )
        return PreparedPart(
            count: count,
            positions: mesh.positions,
            quats: streams.orientation(),
            colors: mesh.colors,
            uvs: mesh.uvs,
            indices: streams.indices,
            box: MeshMath.box(mesh.bounds),
            materialId: spec.hasMaterial ? spec.material : nil,
            data: PartData(streams)
        )
    }

    private func importedPart(_ primitive: Sceneapi_V1_PrimitiveDesc) -> PreparedPart? {
        let material: String? = primitive.hasMaterial ? primitive.material : nil
        if primitive.hasBaked {
            return bakedPart(primitive.baked, material: material)
        }
        guard primitive.hasPositions, let positions = readBytes(primitive.positions)?.floats() else {
            return nil
        }
        let streams: MeshStreams = .init(
            positions: positions,
            normals: floats(primitive.hasNormals, primitive.normals),
            uvs: floats(primitive.hasUvs, primitive.uvs),
            colors: floats(primitive.hasColors, primitive.colors),
            tangents: floats(primitive.hasTangents, primitive.tangents),
            indices: importedIndices(primitive, vertexCount: positions.count / VertexLayout.positionComponents)
        )
        return PreparedPart(streams: streams, material: material)
    }

    private func importedIndices(_ primitive: Sceneapi_V1_PrimitiveDesc, vertexCount: Int) -> [UInt32] {
        guard primitive.hasIndices, let bytes = readBytes(primitive.indices) else {
            return (0..<UInt32(vertexCount)).map(\.self)
        }
        guard primitive.indexType == .u16 else {
            return bytes.uint32s()
        }
        let size: Int = MemoryLayout<UInt16>.size
        return bytes.withUnsafeBytes { raw in
            (0..<raw.count / size).map { UInt32(raw.loadUnaligned(fromByteOffset: $0 * size, as: UInt16.self)) }
        }
    }

    private func floats(_ has: Bool, _ slice: Sceneapi_V1_Slice) -> [Float] {
        has ? readBytes(slice)?.floats() ?? [] : []
    }

    private func bakedPart(_ slice: Sceneapi_V1_Slice, material: String?) -> PreparedPart? {
        let blob: Data? = folder.data(slice.uri)?.region(Int(slice.offset), Int(slice.length))
        return BakedMesh.part(blob, uri: slice.uri, material: material)
    }

    private func readBytes(_ slice: Sceneapi_V1_Slice) -> Data? {
        let file: Data
        if let cached = files[slice.uri] {
            file = cached
        } else {
            guard let loaded = folder.data(slice.uri) else {
                return nil
            }
            files[slice.uri] = loaded
            file = loaded
        }
        return file.region(Int(slice.offset), Int(slice.length))
    }

    private func createPart(_ part: PreparedPart) -> GeometryPart {
        guard
            let vertices = skf_vertex_buffer_create(engine, UInt32(part.count), false),
            let indices = skf_index_buffer_create(engine, UInt32(part.indices.count))
        else {
            preconditionFailure("Filament could not allocate buffers for \(part.count) vertices")
        }
        let streams: [(slot: UInt32, bytes: Data)] = [
            (VertexLayout.positionSlot, part.positions),
            (VertexLayout.orientationSlot, part.quats),
            (VertexLayout.colorSlot, part.colors),
            (VertexLayout.uvSlot, part.uvs)
        ]
        for stream in streams {
            stream.bytes.withUnsafeBytes { raw in
                skf_vertex_buffer_set(engine, vertices, stream.slot, raw.baseAddress, raw.count)
            }
        }
        part.indices.withUnsafeBufferPointer { skf_index_buffer_set(engine, indices, $0.baseAddress, $0.count) }
        return GeometryPart(
            vertices: vertices,
            indices: indices,
            box: part.box,
            materialId: part.materialId,
            data: part.data
        )
    }

    deinit {}
}

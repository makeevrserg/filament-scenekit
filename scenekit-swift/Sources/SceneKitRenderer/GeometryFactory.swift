import Foundation
import SceneKitCore
import SceneKitFilament

final class PartData {
    private let loadPositions: () -> [Float]
    private let loadNormals: () -> [Float]?
    private let loadUvs: () -> [Float]?
    private let loadIndices: () -> [UInt32]
    lazy var positions: [Float] = loadPositions()
    lazy var normals: [Float]? = loadNormals()
    lazy var uvs: [Float]? = loadUvs()
    lazy var indices: [UInt32] = loadIndices()

    init(positions: @escaping () -> [Float], normals: @escaping () -> [Float]?, uvs: @escaping () -> [Float]?, indices: @escaping () -> [UInt32]) {
        loadPositions = positions
        loadNormals = normals
        loadUvs = uvs
        loadIndices = indices
    }
}

struct GeometryPart {
    let vertices: OpaquePointer
    let indices: OpaquePointer
    let box: SKFBox
    let materialId: String?
    let data: PartData
}

struct DatablockGeometry {
    let parts: [GeometryPart]
    let procedural: Bool
}

private struct PreparedPart {
    let count: Int
    let positions: Data
    let quats: Data
    let colors: Data
    let uvs: Data
    let indices: [UInt32]
    let box: SKFBox
    let materialId: String?
    let data: PartData
}

func orientation(count: Int, positions: [Float], normals: [Float]?, uvs: [Float]?, tangents: [Float]?, indices: [UInt32]) -> Data {
    var quats = [Int16](repeating: 0, count: count * 4)
    guard positions.count >= count * 3 else { return Data(count: count * 8) }
    let usableUvs = uvs.flatMap { $0.count >= count * 2 ? $0 : nil }
    let normals = normals.flatMap { $0.count >= count * 3 ? $0 : nil }
    let tangents = tangents.flatMap { $0.count >= count * 4 ? $0 : nil }
    positions.withUnsafeBufferPointer { p in
        indices.withUnsafeBufferPointer { i in
            optionalPointer(normals) { n in
                optionalPointer(usableUvs) { u in
                    optionalPointer(tangents) { t in
                        quats.withUnsafeMutableBufferPointer { out in
                            skf_orientation(UInt32(count), p.baseAddress, n, u, t, i.baseAddress, indices.count / 3, out.baseAddress)
                        }
                    }
                }
            }
        }
    }
    return quats.withUnsafeBufferPointer { Data(buffer: $0) }
}

private func optionalPointer<R>(_ values: [Float]?, _ body: (UnsafePointer<Float>?) -> R) -> R {
    guard let values else { return body(nil) }
    return values.withUnsafeBufferPointer { body($0.baseAddress) }
}

func makeBox(_ bounds: [Float]) -> SKFBox {
    SKFBox(
        cx: (bounds[0] + bounds[3]) / 2, cy: (bounds[1] + bounds[4]) / 2, cz: (bounds[2] + bounds[5]) / 2,
        hx: max((bounds[3] - bounds[0]) / 2, 1e-3), hy: max((bounds[4] - bounds[1]) / 2, 1e-3), hz: max((bounds[5] - bounds[2]) / 2, 1e-3)
    )
}

func boundingBox(_ positions: UnsafeBufferPointer<Float>) -> [Float] {
    var bounds: [Float] = [.greatestFiniteMagnitude, .greatestFiniteMagnitude, .greatestFiniteMagnitude,
                           -.greatestFiniteMagnitude, -.greatestFiniteMagnitude, -.greatestFiniteMagnitude]
    for (index, value) in positions.enumerated() {
        let axis = index % 3
        bounds[axis] = min(bounds[axis], value)
        bounds[axis + 3] = max(bounds[axis + 3], value)
    }
    return bounds
}

final class GeometryFactory {
    private let engine: OpaquePointer
    private let folder: SceneFolder
    private var files: [String: Data] = [:]
    private var created: [GeometryPart] = []

    init(engine: OpaquePointer, folder: SceneFolder) {
        self.engine = engine
        self.folder = folder
    }

    func build(_ block: Sceneapi_V1_DatablockDesc) -> DatablockGeometry? {
        let parts = prepareParts(block).map(createPart)
        if parts.isEmpty { return nil }
        created += parts
        return DatablockGeometry(parts: parts, procedural: block.hasProcedural)
    }

    func finishPreparing() {
        files.removeAll()
    }

    func reshape(_ part: GeometryPart, positions: [Float], normals: [Float]?) {
        let count = positions.count / 3
        let data = part.data
        guard count == data.positions.count / 3 else { return }
        let usableNormals = normals.flatMap { $0.count == positions.count ? $0 : nil }
        let quats = orientation(count: count, positions: positions, normals: usableNormals, uvs: data.uvs, tangents: nil, indices: data.indices)
        positions.withUnsafeBytes { skf_vertex_buffer_set(engine, part.vertices, 0, $0.baseAddress, $0.count) }
        quats.withUnsafeBytes { skf_vertex_buffer_set(engine, part.vertices, 1, $0.baseAddress, $0.count) }
    }

    func close() {
        for part in created {
            skf_vertex_buffer_destroy(engine, part.vertices)
            skf_index_buffer_destroy(engine, part.indices)
        }
        created.removeAll()
    }

    private func prepareParts(_ block: Sceneapi_V1_DatablockDesc) -> [PreparedPart] {
        if block.hasProcedural { return [proceduralPart(block.procedural)].compactMap { $0 } }
        return block.primitives.primitives.compactMap(importedPart)
    }

    private func proceduralPart(_ spec: Sceneapi_V1_ProceduralDesc) -> PreparedPart? {
        let mesh: MeshData
        switch spec.shape {
        case let .sphere(sphere)?:
            let segments = max(sphere.segments, 3)
            mesh = sphereMesh(radius: sphere.radius, longitudeSegments: segments, latitudeSegments: max(segments / 2, 2), flipV: false)
        case let .plane(plane)?:
            mesh = planeMesh(width: plane.width, depth: plane.depth, segmentsX: max(plane.segmentsX, 1), segmentsY: max(plane.segmentsY, 1),
                             orientation: plane.orientation, flipV: false)
        case nil:
            return nil
        }
        let count = Int(mesh.vertexCount)
        guard count > 0, !mesh.indices.isEmpty else { return nil }
        let positions = mesh.positions.floats()
        let normals = mesh.normals.floats()
        let uvs = mesh.uvs.floats()
        let indices = mesh.indices.uint32s()
        let quats = orientation(count: count, positions: positions, normals: normals, uvs: uvs, tangents: nil, indices: indices)
        let data = PartData(positions: { positions }, normals: { normals }, uvs: { uvs }, indices: { indices })
        return PreparedPart(count: count, positions: mesh.positions, quats: quats, colors: mesh.colors, uvs: mesh.uvs, indices: indices,
                            box: makeBox(mesh.bounds), materialId: spec.hasMaterial ? spec.material : nil, data: data)
    }

    private func importedPart(_ primitive: Sceneapi_V1_PrimitiveDesc) -> PreparedPart? {
        let material = primitive.hasMaterial ? primitive.material : nil
        if primitive.hasBaked { return bakedPart(primitive.baked, material: material) }
        guard primitive.hasPositions, let positions = readBytes(primitive.positions)?.floats() else { return nil }
        let indices: [UInt32]
        if primitive.hasIndices, let bytes = readBytes(primitive.indices) {
            if primitive.indexType == .u16 {
                indices = bytes.withUnsafeBytes { raw in (0..<raw.count / 2).map { UInt32(raw.loadUnaligned(fromByteOffset: $0 * 2, as: UInt16.self)) } }
            } else {
                indices = bytes.uint32s()
            }
        } else {
            indices = (0..<UInt32(positions.count / 3)).map { $0 }
        }
        func floats(_ has: Bool, _ slice: Sceneapi_V1_Slice) -> [Float]? { has ? readBytes(slice)?.floats() : nil }
        return makePart(
            positions: positions,
            normals: floats(primitive.hasNormals, primitive.normals),
            uvs: floats(primitive.hasUvs, primitive.uvs),
            colors: floats(primitive.hasColors, primitive.colors),
            tangents: floats(primitive.hasTangents, primitive.tangents),
            indices: indices,
            material: material
        )
    }

    private func bakedPart(_ slice: Sceneapi_V1_Slice, material: String?) -> PreparedPart? {
        guard let blob = folder.data(slice.uri)?.region(Int(slice.offset), Int(slice.length)), blob.count >= 88,
              blob.int32(at: 0) == 0x314D4B53, blob.int32(at: 4) == 1 else {
            print("baked mesh unreadable: \(slice.uri)")
            return nil
        }
        func section(_ index: Int) -> Data? {
            let at = 40 + index * 8
            let length = Int(blob.int32(at: at + 4))
            return length == 0 ? nil : blob.region(Int(blob.int32(at: at)), length)
        }
        let count = Int(blob.int32(at: 8))
        guard count > 0, let indexBytes = section(5), !indexBytes.isEmpty,
              let positionBytes = section(0), let uvBytes = section(2), let colors = section(4) else { return nil }
        let positions = positionBytes.floats()
        let normals = section(1)?.floats()
        let uvs = uvBytes.floats()
        guard positions.count == count * 3, uvs.count >= count * 2, colors.count >= count * 4 else {
            print("baked mesh \(slice.uri) sections do not match \(count) vertices")
            return nil
        }
        let indices = indexBytes.uint32s()
        let orientUvs = blob.int32(at: 12) & 1 != 0 ? uvs : nil
        let quats = orientation(count: count, positions: positions, normals: normals, uvs: orientUvs, tangents: section(3)?.floats(), indices: indices)
        let bounds = (0..<6).map { blob.float(at: 16 + $0 * 4) }
        let data = PartData(positions: { positions }, normals: { normals }, uvs: { orientUvs }, indices: { indices })
        return PreparedPart(count: count, positions: positionBytes, quats: quats, colors: colors, uvs: uvBytes, indices: indices,
                            box: makeBox(bounds), materialId: material, data: data)
    }

    private func readBytes(_ slice: Sceneapi_V1_Slice) -> Data? {
        let file: Data
        if let cached = files[slice.uri] {
            file = cached
        } else {
            guard let loaded = folder.data(slice.uri) else { return nil }
            files[slice.uri] = loaded
            file = loaded
        }
        return file.region(Int(slice.offset), Int(slice.length))
    }

    private func makePart(positions: [Float], normals: [Float]?, uvs: [Float]?, colors: [Float]?, tangents: [Float]?, indices: [UInt32], material: String?) -> PreparedPart? {
        let count = positions.count / 3
        guard count > 0, !indices.isEmpty else { return nil }
        let quats = orientation(count: count, positions: positions, normals: normals, uvs: uvs, tangents: tangents, indices: indices)
        var colorBytes = [UInt8](repeating: 255, count: count * 4)
        if let colors, colors.count >= count * 4 {
            for index in 0..<count * 4 { colorBytes[index] = UInt8(min(max(colors[index], 0), 1) * 255 + 0.5) }
        }
        let uvValues = uvs.flatMap { $0.count >= count * 2 ? $0 : nil } ?? [Float](repeating: 0, count: count * 2)
        let bounds = positions.withUnsafeBufferPointer(boundingBox)
        let data = PartData(positions: { positions }, normals: { normals }, uvs: { uvs }, indices: { indices })
        return PreparedPart(count: count, positions: positions.bytes, quats: quats, colors: Data(colorBytes), uvs: uvValues.bytes, indices: indices,
                            box: makeBox(bounds), materialId: material, data: data)
    }

    private func createPart(_ part: PreparedPart) -> GeometryPart {
        let vertices = skf_vertex_buffer_create(engine, UInt32(part.count), false)!
        for (index, buffer) in [part.positions, part.quats, part.colors, part.uvs].enumerated() {
            buffer.withUnsafeBytes { skf_vertex_buffer_set(engine, vertices, UInt32(index), $0.baseAddress, $0.count) }
        }
        let indices = skf_index_buffer_create(engine, UInt32(part.indices.count))!
        part.indices.withUnsafeBufferPointer { skf_index_buffer_set(engine, indices, $0.baseAddress, $0.count) }
        return GeometryPart(vertices: vertices, indices: indices, box: part.box, materialId: part.materialId, data: part.data)
    }
}

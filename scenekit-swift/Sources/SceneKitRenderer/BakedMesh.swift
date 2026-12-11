import Foundation

internal enum BakedMesh {
    private static let magic: Int32 = 0x314D_4B53
    private static let version: Int32 = 1
    private static let headerSize: Int = 88
    private static let versionOffset: Int = 4
    private static let vertexCountOffset: Int = 8
    private static let flagsOffset: Int = 12
    private static let boundsOffset: Int = 16
    private static let sectionTableOffset: Int = 40
    private static let sectionEntrySize: Int = 8
    private static let sectionLengthOffset: Int = 4
    private static let orientUvsFlag: Int32 = 1

    private static let positionSection: Int = 0
    private static let normalSection: Int = 1
    private static let uvSection: Int = 2
    private static let tangentSection: Int = 3
    private static let colorSection: Int = 4
    private static let indexSection: Int = 5

    internal static func part(_ data: Data?, uri: String, material: String?) -> PreparedPart? {
        guard let blob = validated(data) else {
            print("baked mesh unreadable: \(uri)")
            return nil
        }
        let count: Int = .init(blob.int32(at: vertexCountOffset))
        guard
            count > 0,
            let indexBytes = section(blob, indexSection),
            !indexBytes.isEmpty,
            let positionBytes = section(blob, positionSection),
            let uvBytes = section(blob, uvSection),
            let colors = section(blob, colorSection)
        else {
            return nil
        }
        let uvs: [Float] = uvBytes.floats()
        let orientsUvs: Bool = blob.int32(at: flagsOffset) & orientUvsFlag != 0
        let streams: MeshStreams = .init(
            positions: positionBytes.floats(),
            normals: section(blob, normalSection)?.floats() ?? [],
            uvs: orientsUvs ? uvs : [],
            tangents: section(blob, tangentSection)?.floats() ?? [],
            indices: indexBytes.uint32s()
        )
        guard
            streams.positions.count == count * VertexLayout.positionComponents,
            uvs.count >= count * VertexLayout.uvComponents,
            colors.count >= count * VertexLayout.colorComponents
        else {
            print("baked mesh \(uri) sections do not match \(count) vertices")
            return nil
        }
        return PreparedPart(
            count: count,
            positions: positionBytes,
            quats: streams.orientation(),
            colors: colors,
            uvs: uvBytes,
            indices: streams.indices,
            box: MeshMath.box(bounds(blob)),
            materialId: material,
            data: PartData(streams)
        )
    }

    private static func validated(_ blob: Data?) -> Data? {
        guard
            let blob,
            blob.count >= headerSize,
            blob.int32(at: 0) == magic,
            blob.int32(at: versionOffset) == version
        else {
            return nil
        }
        return blob
    }

    private static func bounds(_ blob: Data) -> [Float] {
        (0..<VertexLayout.boundsComponents).map { index in
            blob.float(at: boundsOffset + index * MemoryLayout<Float>.size)
        }
    }

    private static func section(_ blob: Data, _ index: Int) -> Data? {
        let entry: Int = sectionTableOffset + index * sectionEntrySize
        let length: Int = .init(blob.int32(at: entry + sectionLengthOffset))
        return length == 0 ? nil : blob.region(Int(blob.int32(at: entry)), length)
    }
}

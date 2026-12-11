internal final class PartData {
    internal lazy var positions: [Float] = loadPositions()
    internal lazy var normals: [Float] = loadNormals()
    internal lazy var uvs: [Float] = loadUvs()
    internal lazy var indices: [UInt32] = loadIndices()

    private let loadPositions: () -> [Float]
    private let loadNormals: () -> [Float]
    private let loadUvs: () -> [Float]
    private let loadIndices: () -> [UInt32]

    internal init(
        positions: @escaping () -> [Float],
        normals: @escaping () -> [Float],
        uvs: @escaping () -> [Float],
        indices: @escaping () -> [UInt32]
    ) {
        loadPositions = positions
        loadNormals = normals
        loadUvs = uvs
        loadIndices = indices
    }

    deinit {}
}

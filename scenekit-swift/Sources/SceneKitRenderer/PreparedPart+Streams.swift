import Foundation

extension PreparedPart {
    private static let colorScale: Float = 255
    private static let colorRounding: Float = 0.5
    private static let opaqueWhite: UInt8 = 255

    internal init?(streams: MeshStreams, material: String?) {
        let count: Int = streams.vertexCount
        guard count > 0, !streams.indices.isEmpty else {
            return nil
        }
        let channels: Int = count * VertexLayout.colorComponents
        var colorBytes: [UInt8] = .init(repeating: Self.opaqueWhite, count: channels)
        if streams.colors.count >= channels {
            for index in 0..<channels {
                colorBytes[index] = UInt8(min(max(streams.colors[index], 0), 1) * Self.colorScale + Self.colorRounding)
            }
        }
        let uvCount: Int = count * VertexLayout.uvComponents
        let uvValues: [Float] = streams.uvs.count >= uvCount ? streams.uvs : .init(repeating: 0, count: uvCount)
        self.init(
            count: count,
            positions: streams.positions.bytes,
            quats: streams.orientation(),
            colors: Data(colorBytes),
            uvs: uvValues.bytes,
            indices: streams.indices,
            box: MeshMath.box(streams.positions.withUnsafeBufferPointer(MeshMath.boundingBox)),
            materialId: material,
            data: PartData(streams)
        )
    }
}

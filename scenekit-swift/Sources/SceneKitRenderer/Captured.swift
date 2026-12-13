import SceneKitCore

internal struct Captured: @unchecked Sendable {
    internal let streams: MeshStreams
    internal let uvBytes: [UInt8]
    internal let flowBytes: [UInt8]
    internal let groups: [GeometryGroup]
    internal let wanted: [String?]

    internal init(geometry: GeometryView, base: UnsafeRawPointer, wanted: [String?]) {
        func region(_ range: ByteRange) -> UnsafeRawBufferPointer {
            UnsafeRawBufferPointer(start: base.advanced(by: Int(range.offset)), count: Int(range.length))
        }
        streams = MeshStreams(
            positions: Array(region(geometry.positions).bindMemory(to: Float.self)),
            normals: Array(region(geometry.normals).bindMemory(to: Float.self)),
            uvs: Array(region(geometry.uvs).bindMemory(to: Float.self)),
            indices: Array(region(geometry.indices).bindMemory(to: UInt32.self))
        )
        uvBytes = Array(region(geometry.uvs))
        flowBytes = Array(region(geometry.flow))
        groups = geometry.groups
        self.wanted = wanted
    }
}

internal enum VertexLayout {
    internal static let positionSlot: UInt32 = 0
    internal static let orientationSlot: UInt32 = 1
    internal static let colorSlot: UInt32 = 2
    internal static let uvSlot: UInt32 = 3
    internal static let flowSlot: UInt32 = 4

    internal static let positionComponents: Int = 3
    internal static let orientationComponents: Int = 4
    internal static let colorComponents: Int = 4
    internal static let uvComponents: Int = 2
    internal static let flowComponents: Int = 4
    internal static let triangleCorners: Int = 3
    internal static let boundsComponents: Int = 6

    internal static let positionBytes: Int = positionComponents * MemoryLayout<Float>.size
    internal static let uvBytes: Int = uvComponents * MemoryLayout<Float>.size
    internal static let flowBytes: Int = flowComponents * MemoryLayout<Float>.size
}

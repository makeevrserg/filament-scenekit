internal struct SamplerSpec: Hashable {
    internal let name: String
    internal let type: String
    internal let srgb: Bool
    internal let width: Int
    internal let height: Int
    internal let textures: [Int]

    internal var key: String { "\(srgb):\(width)x\(height):\(textures)" }
}

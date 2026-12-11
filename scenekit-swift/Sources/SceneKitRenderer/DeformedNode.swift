internal final class DeformedNode {
    internal let node: Int
    internal let uid: String
    internal let parts: [GeometryPart]
    internal var revision: UInt64?

    internal init(node: Int, uid: String, parts: [GeometryPart]) {
        self.node = node
        self.uid = uid
        self.parts = parts
    }

    deinit {}
}

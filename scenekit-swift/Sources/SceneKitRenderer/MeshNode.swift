internal final class MeshNode {
    internal let node: Int
    internal let entity: UInt32
    internal var inScene: Bool = false

    internal init(node: Int, entity: UInt32) {
        self.node = node
        self.entity = entity
    }

    deinit {}
}

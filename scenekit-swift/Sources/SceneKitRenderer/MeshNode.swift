internal final class MeshNode {
    internal let node: Int
    internal let entity: UInt32
    internal let clearable: [MaterialState]
    internal var inScene: Bool = false

    internal init(node: Int, entity: UInt32, clearable: [MaterialState] = []) {
        self.node = node
        self.entity = entity
        self.clearable = clearable
    }

    internal var isClear: Bool { !clearable.isEmpty && clearable.allSatisfy(\.isClear) }

    deinit {}
}

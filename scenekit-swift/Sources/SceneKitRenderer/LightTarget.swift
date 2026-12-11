internal final class LightTarget {
    internal let nodes: [LightNode]
    internal var intensity: Float?
    internal var inner: Float?
    internal var outer: Float?

    internal init(nodes: [LightNode]) {
        self.nodes = nodes
    }

    internal func update(_ field: LightField, _ value: Float) {
        switch field {
        case .intensity:
            intensity = value

        case .innerCone:
            inner = value

        case .outerCone:
            outer = value
        }
    }

    deinit {}
}

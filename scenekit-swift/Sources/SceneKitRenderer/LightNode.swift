internal final class LightNode {
    internal let node: Int
    internal let entity: UInt32
    internal let light: Sceneapi_V1_LightDesc
    internal var intensity: Float
    internal var inScene: Bool = false
    internal var innerCone: Float
    internal var outerCone: Float

    internal init(node: Int, entity: UInt32, light: Sceneapi_V1_LightDesc, intensity: Float) {
        self.node = node
        self.entity = entity
        self.light = light
        self.intensity = intensity
        innerCone = light.innerCone
        outerCone = light.outerCone
    }

    deinit {}
}

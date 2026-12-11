internal final class MaterialUniform {
    internal let state: MaterialState
    internal let spec: UniformSpec

    internal init(state: MaterialState, spec: UniformSpec) {
        self.state = state
        self.spec = spec
    }

    deinit {}
}

internal final class MaterialState {
    internal let params: MaterialParams
    internal let specs: [String: UniformSpec]
    internal var values: [String: [Float]]
    internal var uniforms: [String: MaterialUniform] = [:]
    internal var instances: [OpaquePointer] = []

    internal init(params: MaterialParams) {
        self.params = params
        specs = Dictionary(params.uniforms.map { ($0.name, $0) }) { first, _ in first }
        values = Dictionary(params.uniforms.map { ($0.name, $0.initial) }) { first, _ in first }
    }

    deinit {}
}

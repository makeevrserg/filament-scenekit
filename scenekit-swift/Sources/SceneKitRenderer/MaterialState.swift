internal final class MaterialState {
    internal let params: MaterialParams
    internal let specs: [String: UniformSpec]
    internal var values: [String: [Float]]
    internal var uniforms: [String: MaterialUniform] = [:]
    internal var instances: [OpaquePointer] = []

    internal var isClear: Bool {
        guard let mix = params.clearWhen["mix"], let color = params.clearWhen["color"],
            let amount = values[mix]?.first, let rgb = values[color]
        else {
            return false
        }
        return amount <= 0 && rgb.allSatisfy { $0 == 0 }
    }

    internal init(params: MaterialParams) {
        self.params = params
        specs = Dictionary(params.uniforms.map { ($0.name, $0) }) { first, _ in first }
        values = Dictionary(params.uniforms.map { ($0.name, $0.initial) }) { first, _ in first }
    }

    deinit {}
}

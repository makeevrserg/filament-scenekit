internal struct MaterialParams {
    internal let uniforms: [UniformSpec]
    internal let samplers: [SamplerSpec]
    internal let paths: [String: String]
    internal let blending: String
    internal let shaders: [String: String]
    internal let shaderKeys: [String: String]
    internal let clearWhen: [String: String]
}

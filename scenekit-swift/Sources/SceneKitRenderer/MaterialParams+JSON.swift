extension MaterialParams {
    private static let shaderSourceSuffix: String = ".mat"

    internal init(json root: [String: Any]) {
        func floats(_ value: Any?) -> [Float] {
            if let list = value as? [Double] {
                return list.map(Float.init)
            }
            if let number = value as? Double {
                return [Float(number)]
            }
            return [0]
        }
        let uniforms: [UniformSpec] = (root["uniforms"] as? [[String: Any]] ?? []).map { uniform in
            UniformSpec(
                name: uniform["name"] as? String ?? "",
                type: uniform["type"] as? String ?? "",
                initial: floats(uniform["default"])
            )
        }
        let samplers: [SamplerSpec] = (root["samplers"] as? [[String: Any]] ?? []).map { sampler in
            SamplerSpec(
                name: sampler["name"] as? String ?? "",
                type: sampler["type"] as? String ?? "",
                srgb: sampler["srgb"] as? Bool ?? false,
                width: Self.integer(sampler["width"]) ?? 1,
                height: Self.integer(sampler["height"]) ?? 1,
                textures: Self.textureIndices(sampler["textures"])
            )
        }
        var paths: [String: String] = [:]
        for (key, value) in root["paths"] as? [String: Any] ?? [:] {
            if let uniform = (value as? [String: Any])?["uniform"] as? String { paths[key] = uniform }
        }
        var shaders: [String: String] = [:]
        var shaderKeys: [String: String] = [:]
        for variant in root["variants"] as? [[String: Any]] ?? [] {
            guard let path = variant["file"] as? String else {
                continue
            }
            let file: String = path.hasSuffix(Self.shaderSourceSuffix)
                ? String(path.dropLast(Self.shaderSourceSuffix.count)) : path
            if let kind = variant["kind"] as? String { shaders[kind] = file }
            if let key = variant["key"] as? String { shaderKeys[file] = key }
        }
        self.init(
            uniforms: uniforms,
            samplers: samplers,
            paths: paths,
            blending: root["blending"] as? String ?? "",
            shaders: shaders,
            shaderKeys: shaderKeys,
            clearWhen: root["clearWhen"] as? [String: String] ?? [:]
        )
    }

    private static func integer(_ value: Any?) -> Int? {
        if let integer = value as? Int {
            return integer
        }
        guard let number = value as? Double else {
            return nil
        }
        return Int(exactly: number.rounded(.towardZero))
    }

    private static func textureIndices(_ value: Any?) -> [Int] {
        let items: [Any] = value as? [Any] ?? []
        let indices: [Int] = items.compactMap(integer)
        return indices.count == items.count ? indices : []
    }
}

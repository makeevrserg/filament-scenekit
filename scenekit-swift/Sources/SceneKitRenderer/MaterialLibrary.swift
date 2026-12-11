import Foundation
import SceneKitFilament

internal final class MaterialLibrary {
    internal static let instanceColumns: Int = 4
    private static let componentsPerTexel: Int = 4
    private static let texelBytes: Int = MemoryLayout<SIMD4<Float>>.stride
    private static let translationColumn: Int = 3
    private static let vectorZIndex: Int = 2
    private static let vectorWIndex: Int = 3
    private static let constantVariants: [UInt32] = [
        UInt32(SKFVariantDirectionalLighting), UInt32(SKFVariantDynamicLighting), UInt32(SKFVariantFog)
    ]

    private let runtime: SceneKitRuntime
    private let engine: OpaquePointer
    private let folder: SceneFolder
    private let paramsRoot: String
    private let textureUris: [String]
    private let bakedTextureUris: [String]
    private let bakedAstcTextureUris: [String]
    private let compileVariants: CompileVariants
    private var materials: [String: OpaquePointer?] = [:]
    private var states: [String: MaterialState?] = [:]
    private var imageArrays: [String: OpaquePointer] = [:]
    private var sharedInstances: [String: OpaquePointer?] = [:]
    private var everyInstance: [OpaquePointer] = []
    private var everyTexture: [OpaquePointer] = []
    private lazy var fallbackArray: OpaquePointer = solidArray()

    internal init(
        runtime: SceneKitRuntime,
        folder: SceneFolder,
        paramsRoot: String,
        description: Sceneapi_V1_SceneDescription,
        compileVariants: CompileVariants
    ) {
        self.runtime = runtime
        engine = runtime.engine
        self.folder = folder
        self.paramsRoot = paramsRoot
        textureUris = description.textureUris
        bakedTextureUris = description.bakedTextureUris
        bakedAstcTextureUris = description.bakedAstcTextureUris
        self.compileVariants = compileVariants
    }

    internal func blending(_ id: String) -> String { state(id)?.params.blending ?? "" }

    internal func hasFlow(_ id: String) -> Bool { state(id)?.params.shaders["flow"] != nil }

    internal func hasMotion(_ id: String) -> Bool { state(id)?.params.shaders["motion"] != nil }

    internal func prepare(_ id: String, kind: MeshKind, priority: SKFCompilePriority) {
        guard let state = state(id) else {
            return
        }
        _ = resolveShader(state.params, kind: kind, priority: priority)
    }

    internal func shared(_ id: String, kind: MeshKind) -> OpaquePointer? {
        let key: String = "\(id)|\(kind)"
        if let instance = sharedInstances[key] {
            return instance
        }
        let instance: OpaquePointer? = instantiate(id, kind: kind, instanceTransforms: nil)
        sharedInstances[key] = instance
        return instance
    }

    internal func instantiate(_ id: String, kind: MeshKind, instanceTransforms: OpaquePointer?) -> OpaquePointer? {
        guard let state = state(id) else {
            return nil
        }
        guard let shader = resolveShader(state.params, kind: kind, priority: SKFCompileHigh) else {
            print("material variant missing: \(id) \(kind)")
            return nil
        }
        guard let instance = skf_instance_create(shader.material, shader.file) else {
            return nil
        }
        for spec in state.specs.values {
            write(instance, spec, state.values[spec.name] ?? spec.initial)
        }
        for sampler in state.params.samplers where sampler.type == "sampler2dArray" {
            if skf_material_has_parameter(shader.material, sampler.name) {
                skf_instance_set_texture(instance, sampler.name, imageArray(sampler), SKFSamplerLinearMipmapRepeat)
            }
        }
        if let instanceTransforms, skf_material_has_parameter(shader.material, "instanceTransforms") {
            skf_instance_set_texture(instance, "instanceTransforms", instanceTransforms, SKFSamplerNearestClamp)
        }
        state.instances.append(instance)
        everyInstance.append(instance)
        return instance
    }

    internal func release(_ id: String, instance: OpaquePointer) {
        state(id)?.instances.removeAll { $0 == instance }
        everyInstance.removeAll { $0 == instance }
        skf_instance_destroy(engine, instance)
    }

    internal func findUniform(_ id: String, path: String) -> MaterialUniform? {
        guard let state = state(id), let name = state.params.paths[path], let spec = state.specs[name] else {
            return nil
        }
        if let uniform = state.uniforms[name] {
            return uniform
        }
        let uniform: MaterialUniform = .init(state: state, spec: spec)
        state.uniforms[name] = uniform
        return uniform
    }

    internal func setUniform(_ uniform: MaterialUniform, _ value: [Float]) {
        let state: MaterialState = uniform.state
        if state.values[uniform.spec.name] == value {
            return
        }
        state.values[uniform.spec.name] = value
        state.instances.forEach { write($0, uniform.spec, value) }
    }

    internal func createInstanceTexture(rows: Int, columns: Int) -> OpaquePointer {
        guard let texture = skf_texture_create(
            engine,
            UInt32(columns),
            UInt32(rows),
            1,
            1,
            SKFTextureRGBA32F,
            false,
            false
        ) else {
            preconditionFailure("Filament could not allocate a texture")
        }
        everyTexture.append(texture)
        return texture
    }

    internal func uploadInstances(_ texture: OpaquePointer, rows: UnsafeRawBufferPointer, columns: Int, height: Int) {
        let bytes: Int = columns * height * Self.texelBytes
        if rows.count == bytes {
            skf_texture_set_image(
                engine,
                texture,
                0,
                0,
                0,
                0,
                UInt32(columns),
                UInt32(height),
                1,
                rows.baseAddress,
                bytes,
                SKFTextureRGBA32F
            )
            return
        }
        var padded: [UInt8] = .init(repeating: 0, count: bytes)
        padded.withUnsafeMutableBytes { target in
            if let source = rows.baseAddress, let destination = target.baseAddress {
                destination.copyMemory(from: source, byteCount: min(rows.count, bytes))
            }
        }
        padded.withUnsafeBytes { buffer in
            skf_texture_set_image(
                engine,
                texture,
                0,
                0,
                0,
                0,
                UInt32(columns),
                UInt32(height),
                1,
                buffer.baseAddress,
                bytes,
                SKFTextureRGBA32F
            )
        }
    }

    internal func uploadInstancePositions(_ texture: OpaquePointer, rows: UnsafeRawBufferPointer, count: Int) -> Int {
        let stride: Int = Self.instanceColumns * Self.texelBytes
        guard count > 0, count <= rows.count / stride, let source = rows.baseAddress else {
            return 0
        }
        let bytes: Int = count * Self.texelBytes
        var positions: [UInt8] = .init(repeating: 0, count: bytes)
        positions.withUnsafeMutableBytes { target in
            guard let destination = target.baseAddress else {
                return
            }
            for row in 0..<count {
                let offset: Int = row * stride + Self.translationColumn * Self.texelBytes
                destination.advanced(by: row * Self.texelBytes).copyMemory(
                    from: source.advanced(by: offset),
                    byteCount: Self.texelBytes
                )
            }
        }
        positions.withUnsafeBytes { buffer in
            skf_texture_set_image(
                engine,
                texture,
                0,
                UInt32(Self.translationColumn),
                0,
                0,
                1,
                UInt32(count),
                1,
                buffer.baseAddress,
                bytes,
                SKFTextureRGBA32F
            )
        }
        return bytes
    }

    internal func setMotionUniforms(_ instance: OpaquePointer, _ values: [Float]) {
        guard skf_material_has_parameter(skf_instance_material(instance), "motion") else {
            return
        }
        values.withUnsafeBufferPointer { buffer in
            let count: Int = values.count / Self.componentsPerTexel
            skf_instance_set_float4_array(instance, "motion", buffer.baseAddress, count)
        }
    }

    internal func releaseTexture(_ texture: OpaquePointer) {
        everyTexture.removeAll { $0 == texture }
        skf_texture_destroy(engine, texture)
    }

    private func write(_ instance: OpaquePointer, _ spec: UniformSpec, _ values: [Float]) {
        guard skf_material_has_parameter(skf_instance_material(instance), spec.name) else {
            return
        }
        func at(_ index: Int, _ fallback: Float = 0) -> Float { index < values.count ? values[index] : fallback }
        switch spec.type {
        case "float":
            skf_instance_set_float(instance, spec.name, at(0))

        case "float3":
            skf_instance_set_float3(instance, spec.name, at(0), at(1), at(Self.vectorZIndex))

        case "float4":
            skf_instance_set_float4(instance, spec.name, at(0), at(1), at(Self.vectorZIndex), at(Self.vectorWIndex, 1))

        default:
            break
        }
    }

    private func shaderFiles(_ params: MaterialParams, kind: MeshKind) -> [String] {
        switch kind {
        case .instanced:
            [params.shaders["instanced"]].compactMap(\.self)

        case .motion:
            [params.shaders["motion"]].compactMap(\.self)

        case .flow:
            [params.shaders["flow"]].compactMap(\.self)

        case .imported:
            [params.shaders["mesh"], params.shaders["generated"]].compactMap(\.self)

        case .generated:
            [params.shaders["generated"]].compactMap(\.self)
        }
    }

    private func resolveShader(_ params: MaterialParams, kind: MeshKind, priority: SKFCompilePriority)
        -> ShaderMaterial? {
        for file in shaderFiles(params, kind: kind) {
            if let material = material(params, file: file, kind: kind, priority: priority) {
                return ShaderMaterial(file: file, material: material)
            }
        }
        return nil
    }

    private func material(_ params: MaterialParams, file: String, kind: MeshKind, priority: SKFCompilePriority)
        -> OpaquePointer? {
        if let cached = materials[file] {
            return cached
        }
        #if os(iOS)
        let shaderRoot: String = folder.exists("materials-ios/\(file).filamat") ? "materials-ios" : "materials"
        #else
        let shaderRoot: String = "materials"
        #endif
        let path: String = "\(shaderRoot)/\(file).filamat"
        let key: String = params.shaderKeys[file] ?? "\(folder.name)/\(file)"
        let material: OpaquePointer? = runtime.resolveMaterial(key: "\(shaderRoot)/\(key)") { folder.data(path) }
        if let material {
            compile(material, kind: kind, priority: priority)
        } else {
            print("material file missing: \(path)")
        }
        materials[file] = material
        return material
    }

    private func compile(_ material: OpaquePointer, kind: MeshKind, priority: SKFCompilePriority) {
        if priority == SKFCompileLow {
            skf_material_compile(material, SKFCompileLow, compileVariants.scene)
            return
        }
        let hasOwnDepthPrograms: Bool = kind == .instanced || kind == .flow || kind == .motion
        if hasOwnDepthPrograms, let depth = compileVariants.firstFrameDepth {
            skf_material_compile(material, SKFCompileHigh, depth)
        }
        let applicable: UInt32 = skf_material_is_unlit(material) ? UInt32(SKFVariantFog) : UInt32(SKFVariantAll)
        let constants: UInt32 = compileVariants.firstFrameConstants & applicable
        for bit in Self.constantVariants where constants & bit != 0 {
            skf_material_compile(material, SKFCompileLow, compileVariants.scene & ~bit)
        }
        skf_material_compile(material, SKFCompileHigh, compileVariants.firstFrame)
        if compileVariants.firstFrame != compileVariants.scene {
            skf_material_compile(material, SKFCompileLow, compileVariants.scene)
        }
    }

    private func state(_ id: String) -> MaterialState? {
        if let state = states[id] {
            return state
        }
        let path: String = "\(paramsRoot)/\(id).params.json"
        guard let data = folder.data(path),
            let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any]
        else {
            print("material params missing: \(path)")
            states[id] = .some(nil)
            return nil
        }
        let state: MaterialState = .init(params: MaterialParams(json: root))
        states[id] = state
        return state
    }

    private func imageArray(_ sampler: SamplerSpec) -> OpaquePointer {
        if let texture = imageArrays[sampler.key] {
            return texture
        }
        let texture: OpaquePointer = buildImageArray(sampler)
        imageArrays[sampler.key] = texture
        return texture
    }

    private func buildImageArray(_ sampler: SamplerSpec) -> OpaquePointer {
        if sampler.textures.isEmpty {
            return fallbackArray
        }
        let layers: [AstcImage] = readAstcArray(sampler)
        if !layers.isEmpty {
            return uploadAstcArray(sampler, layers)
        }
        guard let texture = skf_texture_create(
            engine,
            UInt32(sampler.width),
            UInt32(sampler.height),
            UInt32(sampler.textures.count),
            .max,
            sampler.srgb ? SKFTextureSRGB8A8 : SKFTextureRGBA8,
            true,
            true
        ) else {
            preconditionFailure("Filament could not allocate a texture")
        }
        for (layer, index) in sampler.textures.enumerated() {
            let pixels: Data = readBakedLayer(sampler, index) ?? decodeLayer(sampler, index)
            pixels.withUnsafeBytes { buffer in
                skf_texture_set_image(
                    engine,
                    texture,
                    0,
                    0,
                    0,
                    UInt32(layer),
                    UInt32(sampler.width),
                    UInt32(sampler.height),
                    1,
                    buffer.baseAddress,
                    buffer.count,
                    SKFTextureRGBA8
                )
            }
        }
        skf_texture_generate_mipmaps(engine, texture)
        everyTexture.append(texture)
        return texture
    }

    private func readAstcArray(_ sampler: SamplerSpec) -> [AstcImage] {
        guard runtime.isAstcSupported else {
            return []
        }
        var layers: [AstcImage] = []
        for index in sampler.textures {
            guard index < bakedAstcTextureUris.count, !bakedAstcTextureUris[index].isEmpty,
                let file = folder.data(bakedAstcTextureUris[index])
            else {
                return []
            }
            guard
                let image = AstcImage(ktx: file, width: sampler.width, height: sampler.height, isSrgb: sampler.srgb)
            else {
                let colorSpace: String = sampler.srgb ? "sRGB" : "linear"
                print(
                    "baked ASTC image \(bakedAstcTextureUris[index]) does not fit " +
                        "\(sampler.width)x\(sampler.height) \(colorSpace) 4x4 with a full mip chain"
                )
                return []
            }
            layers.append(image)
        }
        return layers
    }

    private func uploadAstcArray(_ sampler: SamplerSpec, _ layers: [AstcImage]) -> OpaquePointer {
        let format: SKFTextureFormat = sampler.srgb ? SKFTextureAstcSRGB : SKFTextureAstcRGBA
        guard let texture = skf_texture_create(
            engine,
            UInt32(sampler.width),
            UInt32(sampler.height),
            UInt32(layers.count),
            UInt8(layers[0].levels.count),
            format,
            true,
            false
        ) else {
            preconditionFailure("Filament could not allocate a texture")
        }
        for (layer, image) in layers.enumerated() {
            for (level, data) in image.levels.enumerated() {
                data.withUnsafeBytes { buffer in
                    skf_texture_set_image(
                        engine,
                        texture,
                        UInt32(level),
                        0,
                        0,
                        UInt32(layer),
                        UInt32(Ktx2.levelSize(sampler.width, level)),
                        UInt32(Ktx2.levelSize(sampler.height, level)),
                        1,
                        buffer.baseAddress,
                        buffer.count,
                        format
                    )
                }
            }
        }
        everyTexture.append(texture)
        return texture
    }

    private func readBakedLayer(_ sampler: SamplerSpec, _ index: Int) -> Data? {
        guard index < bakedTextureUris.count, !bakedTextureUris[index].isEmpty else {
            return nil
        }
        let uri: String = bakedTextureUris[index]
        guard
            let file = folder.data(uri),
            let level = RgbaImage.baked(file, width: sampler.width, height: sampler.height)
        else {
            print("baked image \(uri) does not fit \(sampler.width)x\(sampler.height) RGBA8")
            return nil
        }
        return level
    }

    private func decodeLayer(_ sampler: SamplerSpec, _ index: Int) -> Data {
        let white: Data = RgbaImage.white(width: sampler.width, height: sampler.height)
        guard index < textureUris.count, !textureUris[index].isEmpty else {
            return white
        }
        let uri: String = textureUris[index]
        guard let bytes = folder.data(uri) else {
            print("image missing: \(uri)")
            return white
        }
        guard let pixels = RgbaImage.decode(bytes, width: sampler.width, height: sampler.height) else {
            print("image \(uri) does not decode to \(sampler.width)x\(sampler.height)")
            return white
        }
        return pixels
    }

    private func solidArray() -> OpaquePointer {
        guard let texture = skf_texture_create(engine, 1, 1, 1, 1, SKFTextureRGBA8, true, false) else {
            preconditionFailure("Filament could not allocate a texture")
        }
        let white: Data = RgbaImage.white(width: 1, height: 1)
        white.withUnsafeBytes { buffer in
            skf_texture_set_image(
                engine, texture, 0, 0, 0, 0, 1, 1, 1, buffer.baseAddress, buffer.count, SKFTextureRGBA8
            )
        }
        everyTexture.append(texture)
        return texture
    }

    internal func close() {
        everyInstance.forEach { skf_instance_destroy(engine, $0) }
        everyTexture.forEach { skf_texture_destroy(engine, $0) }
        everyInstance.removeAll()
        everyTexture.removeAll()
    }

    deinit {}
}

import CoreGraphics
import Foundation
import ImageIO
import SceneKitFilament

enum MeshKind {
    case generated, imported, instanced, flow, motion
}

struct UniformSpec {
    let name: String
    let type: String
    let initial: [Float]
}

struct SamplerSpec: Hashable {
    let name: String
    let type: String
    let srgb: Bool
    let width: Int
    let height: Int
    let textures: [Int]

    var key: String { "\(srgb):\(width)x\(height):\(textures)" }
}

struct MaterialParams {
    let id: String
    let uniforms: [UniformSpec]
    let samplers: [SamplerSpec]
    let paths: [String: String]
    let blending: String
    let shaders: [String: String]
    let shaderKeys: [String: String]
}

struct CompileVariants {
    let scene: UInt32
    let firstFrame: UInt32
    let firstFrameConstants: UInt32
    let firstFrameDepth: UInt32?
}

final class MaterialState {
    let params: MaterialParams
    let specs: [String: UniformSpec]
    var values: [String: [Float]]
    var uniforms: [String: MaterialUniform] = [:]
    var instances: [OpaquePointer] = []

    init(params: MaterialParams) {
        self.params = params
        specs = Dictionary(params.uniforms.map { ($0.name, $0) }, uniquingKeysWith: { first, _ in first })
        values = Dictionary(params.uniforms.map { ($0.name, $0.initial) }, uniquingKeysWith: { first, _ in first })
    }
}

final class MaterialUniform {
    let state: MaterialState
    let spec: UniformSpec

    init(state: MaterialState, spec: UniformSpec) {
        self.state = state
        self.spec = spec
    }
}

private struct ShaderMaterial {
    let file: String
    let material: OpaquePointer
}

final class MaterialLibrary {
    static let instanceColumns = 4
    private static let constantVariants: [UInt32] = [UInt32(SKFVariantDirectionalLighting), UInt32(SKFVariantDynamicLighting), UInt32(SKFVariantFog)]

    private let runtime: SceneKitRuntime
    private let engine: OpaquePointer
    private let folder: SceneFolder
    private let paramsRoot: String
    private let shaderRoot: String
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

    init(runtime: SceneKitRuntime, folder: SceneFolder, paramsRoot: String, description: Sceneapi_V1_SceneDescription, compileVariants: CompileVariants) {
        self.runtime = runtime
        engine = runtime.engine
        self.folder = folder
        self.paramsRoot = paramsRoot
        #if os(iOS)
        shaderRoot = folder.exists("materials-ios") ? "materials-ios" : "materials"
        #else
        shaderRoot = "materials"
        #endif
        textureUris = description.textureUris
        bakedTextureUris = description.bakedTextureUris
        bakedAstcTextureUris = description.bakedAstcTextureUris
        self.compileVariants = compileVariants
    }

    func blending(_ id: String) -> String { state(id)?.params.blending ?? "" }

    func hasFlow(_ id: String) -> Bool { state(id)?.params.shaders["flow"] != nil }

    func hasMotion(_ id: String) -> Bool { state(id)?.params.shaders["motion"] != nil }

    func prepare(_ id: String, kind: MeshKind, priority: SKFCompilePriority) {
        guard let state = state(id) else { return }
        _ = resolveShader(state.params, kind: kind, priority: priority)
    }

    func shared(_ id: String, kind: MeshKind) -> OpaquePointer? {
        let key = "\(id)|\(kind)"
        if let instance = sharedInstances[key] { return instance }
        let instance = instantiate(id, kind: kind, instanceTransforms: nil)
        sharedInstances[key] = instance
        return instance
    }

    func instantiate(_ id: String, kind: MeshKind, instanceTransforms: OpaquePointer?) -> OpaquePointer? {
        guard let state = state(id) else { return nil }
        guard let shader = resolveShader(state.params, kind: kind, priority: SKFCompileHigh) else {
            print("material variant missing: \(id) \(kind)")
            return nil
        }
        guard let instance = skf_instance_create(shader.material, shader.file) else { return nil }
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

    func release(_ id: String, instance: OpaquePointer) {
        state(id)?.instances.removeAll { $0 == instance }
        everyInstance.removeAll { $0 == instance }
        skf_instance_destroy(engine, instance)
    }

    func findUniform(_ id: String, path: String) -> MaterialUniform? {
        guard let state = state(id), let name = state.params.paths[path], let spec = state.specs[name] else { return nil }
        if let uniform = state.uniforms[name] { return uniform }
        let uniform = MaterialUniform(state: state, spec: spec)
        state.uniforms[name] = uniform
        return uniform
    }

    func setUniform(_ uniform: MaterialUniform, _ value: [Float]) {
        let state = uniform.state
        if state.values[uniform.spec.name] == value { return }
        state.values[uniform.spec.name] = value
        state.instances.forEach { write($0, uniform.spec, value) }
    }

    func createInstanceTexture(rows: Int, columns: Int = MaterialLibrary.instanceColumns) -> OpaquePointer {
        let texture = skf_texture_create(engine, UInt32(columns), UInt32(rows), 1, 1, SKFTextureRGBA32F, false, false)!
        everyTexture.append(texture)
        return texture
    }

    func uploadInstances(_ texture: OpaquePointer, rows: UnsafeRawBufferPointer, columns: Int, height: Int) {
        let bytes = columns * height * 16
        if rows.count == bytes {
            skf_texture_set_image(engine, texture, 0, 0, 0, 0, UInt32(columns), UInt32(height), 1, rows.baseAddress, bytes, SKFTextureRGBA32F)
            return
        }
        var padded = [UInt8](repeating: 0, count: bytes)
        padded.withUnsafeMutableBytes { target in
            if let base = rows.baseAddress { target.baseAddress!.copyMemory(from: base, byteCount: min(rows.count, bytes)) }
        }
        padded.withUnsafeBytes {
            skf_texture_set_image(engine, texture, 0, 0, 0, 0, UInt32(columns), UInt32(height), 1, $0.baseAddress, bytes, SKFTextureRGBA32F)
        }
    }

    func uploadInstancePositions(_ texture: OpaquePointer, rows: UnsafeRawBufferPointer, count: Int) -> Int {
        let bytes = count * 16
        var positions = [UInt8](repeating: 0, count: bytes)
        positions.withUnsafeMutableBytes { target in
            for row in 0..<count {
                target.baseAddress!.advanced(by: row * 16).copyMemory(from: rows.baseAddress!.advanced(by: row * 64 + 48), byteCount: 16)
            }
        }
        positions.withUnsafeBytes {
            skf_texture_set_image(engine, texture, 0, 3, 0, 0, 1, UInt32(count), 1, $0.baseAddress, bytes, SKFTextureRGBA32F)
        }
        return bytes
    }

    func setMotionUniforms(_ instance: OpaquePointer, _ values: [Float]) {
        guard skf_material_has_parameter(skf_instance_material(instance), "motion") else { return }
        values.withUnsafeBufferPointer { skf_instance_set_float4_array(instance, "motion", $0.baseAddress, values.count / 4) }
    }

    func releaseTexture(_ texture: OpaquePointer) {
        everyTexture.removeAll { $0 == texture }
        skf_texture_destroy(engine, texture)
    }

    private func write(_ instance: OpaquePointer, _ spec: UniformSpec, _ v: [Float]) {
        guard skf_material_has_parameter(skf_instance_material(instance), spec.name) else { return }
        func at(_ index: Int, _ fallback: Float = 0) -> Float { index < v.count ? v[index] : fallback }
        switch spec.type {
        case "float": skf_instance_set_float(instance, spec.name, at(0))
        case "float3": skf_instance_set_float3(instance, spec.name, at(0), at(1), at(2))
        case "float4": skf_instance_set_float4(instance, spec.name, at(0), at(1), at(2), at(3, 1))
        default: break
        }
    }

    private func shaderFiles(_ params: MaterialParams, kind: MeshKind) -> [String] {
        switch kind {
        case .instanced: [params.shaders["instanced"]].compactMap { $0 }
        case .motion: [params.shaders["motion"]].compactMap { $0 }
        case .flow: [params.shaders["flow"]].compactMap { $0 }
        case .imported: [params.shaders["mesh"], params.shaders["generated"]].compactMap { $0 }
        case .generated: [params.shaders["generated"]].compactMap { $0 }
        }
    }

    private func resolveShader(_ params: MaterialParams, kind: MeshKind, priority: SKFCompilePriority) -> ShaderMaterial? {
        for file in shaderFiles(params, kind: kind) {
            if let material = material(params, file: file, kind: kind, priority: priority) {
                return ShaderMaterial(file: file, material: material)
            }
        }
        return nil
    }

    private func material(_ params: MaterialParams, file: String, kind: MeshKind, priority: SKFCompilePriority) -> OpaquePointer? {
        if let cached = materials[file] { return cached }
        let path = "\(shaderRoot)/\(file).filamat"
        let key = params.shaderKeys[file] ?? "\(folder.name)/\(file)"
        let material = runtime.resolveMaterial(key: "\(shaderRoot)/\(key)") { folder.data(path) }
        if let material { compile(material, kind: kind, priority: priority) } else { print("material file missing: \(path)") }
        materials[file] = material
        return material
    }

    private func compile(_ material: OpaquePointer, kind: MeshKind, priority: SKFCompilePriority) {
        if priority == SKFCompileLow {
            skf_material_compile(material, SKFCompileLow, compileVariants.scene)
            return
        }
        let hasOwnDepthPrograms = kind == .instanced || kind == .flow || kind == .motion
        if hasOwnDepthPrograms, let depth = compileVariants.firstFrameDepth {
            skf_material_compile(material, SKFCompileHigh, depth)
        }
        let applicable = skf_material_is_unlit(material) ? UInt32(SKFVariantFog) : UInt32(SKFVariantAll)
        let constants = compileVariants.firstFrameConstants & applicable
        for bit in Self.constantVariants where constants & bit != 0 {
            skf_material_compile(material, SKFCompileLow, compileVariants.scene & ~bit)
        }
        skf_material_compile(material, SKFCompileHigh, compileVariants.firstFrame)
        if compileVariants.firstFrame != compileVariants.scene {
            skf_material_compile(material, SKFCompileLow, compileVariants.scene)
        }
    }

    private func state(_ id: String) -> MaterialState? {
        if let state = states[id] { return state }
        let path = "\(paramsRoot)/\(id).params.json"
        guard let data = folder.data(path), let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            print("material params missing: \(path)")
            states[id] = .some(nil)
            return nil
        }
        let state = MaterialState(params: parseParams(id, root))
        states[id] = state
        return state
    }

    private func parseParams(_ id: String, _ root: [String: Any]) -> MaterialParams {
        func floats(_ value: Any?) -> [Float]? {
            if let list = value as? [NSNumber] { return list.map(\.floatValue) }
            if let number = value as? NSNumber { return [number.floatValue] }
            return nil
        }
        let uniforms = (root["uniforms"] as? [[String: Any]] ?? []).map { u in
            UniformSpec(name: u["name"] as? String ?? "", type: u["type"] as? String ?? "", initial: floats(u["default"]) ?? [0])
        }
        let samplers = (root["samplers"] as? [[String: Any]] ?? []).map { s in
            SamplerSpec(
                name: s["name"] as? String ?? "",
                type: s["type"] as? String ?? "",
                srgb: s["srgb"] as? Bool ?? false,
                width: (s["width"] as? NSNumber)?.intValue ?? 1,
                height: (s["height"] as? NSNumber)?.intValue ?? 1,
                textures: (s["textures"] as? [NSNumber] ?? []).map(\.intValue)
            )
        }
        var paths: [String: String] = [:]
        for (key, value) in root["paths"] as? [String: Any] ?? [:] {
            if let uniform = (value as? [String: Any])?["uniform"] as? String { paths[key] = uniform }
        }
        var shaders: [String: String] = [:]
        var shaderKeys: [String: String] = [:]
        for variant in root["variants"] as? [[String: Any]] ?? [] {
            guard let file = (variant["file"] as? String).map({ $0.hasSuffix(".mat") ? String($0.dropLast(4)) : $0 }) else { continue }
            if let kind = variant["kind"] as? String { shaders[kind] = file }
            if let key = variant["key"] as? String { shaderKeys[file] = key }
        }
        return MaterialParams(id: id, uniforms: uniforms, samplers: samplers, paths: paths, blending: root["blending"] as? String ?? "", shaders: shaders, shaderKeys: shaderKeys)
    }

    private func imageArray(_ sampler: SamplerSpec) -> OpaquePointer {
        if let texture = imageArrays[sampler.key] { return texture }
        let texture = buildImageArray(sampler)
        imageArrays[sampler.key] = texture
        return texture
    }

    private func buildImageArray(_ sampler: SamplerSpec) -> OpaquePointer {
        if sampler.textures.isEmpty { return fallbackArray }
        if let layers = readAstcArray(sampler) { return uploadAstcArray(sampler, layers) }
        let texture = skf_texture_create(engine, UInt32(sampler.width), UInt32(sampler.height), UInt32(sampler.textures.count), 0xff,
                                         sampler.srgb ? SKFTextureSRGB8A8 : SKFTextureRGBA8, true, true)!
        for (layer, index) in sampler.textures.enumerated() {
            let pixels = readBakedLayer(sampler, index) ?? decodeLayer(sampler, index)
            pixels.withUnsafeBytes {
                skf_texture_set_image(engine, texture, 0, 0, 0, UInt32(layer), UInt32(sampler.width), UInt32(sampler.height), 1, $0.baseAddress, $0.count, SKFTextureRGBA8)
            }
        }
        skf_texture_generate_mipmaps(engine, texture)
        everyTexture.append(texture)
        return texture
    }

    private func readAstcArray(_ sampler: SamplerSpec) -> [AstcImage]? {
        guard runtime.isAstcSupported else { return nil }
        var layers: [AstcImage] = []
        for index in sampler.textures {
            guard index < bakedAstcTextureUris.count, !bakedAstcTextureUris[index].isEmpty,
                  let file = folder.data(bakedAstcTextureUris[index]) else { return nil }
            guard let image = readAstcImage(file, width: sampler.width, height: sampler.height, isSrgb: sampler.srgb) else {
                print("baked ASTC image \(bakedAstcTextureUris[index]) does not fit \(sampler.width)x\(sampler.height) \(sampler.srgb ? "sRGB" : "linear") 4x4 with a full mip chain")
                return nil
            }
            layers.append(image)
        }
        return layers
    }

    private func uploadAstcArray(_ sampler: SamplerSpec, _ layers: [AstcImage]) -> OpaquePointer {
        let format = sampler.srgb ? SKFTextureAstcSRGB : SKFTextureAstcRGBA
        let texture = skf_texture_create(engine, UInt32(sampler.width), UInt32(sampler.height), UInt32(layers.count),
                                         UInt8(layers[0].levels.count), format, true, false)!
        for (layer, image) in layers.enumerated() {
            for (level, data) in image.levels.enumerated() {
                data.withUnsafeBytes {
                    skf_texture_set_image(engine, texture, UInt32(level), 0, 0, UInt32(layer),
                                          UInt32(levelSize(sampler.width, level)), UInt32(levelSize(sampler.height, level)), 1,
                                          $0.baseAddress, $0.count, format)
                }
            }
        }
        everyTexture.append(texture)
        return texture
    }

    private func readBakedLayer(_ sampler: SamplerSpec, _ index: Int) -> Data? {
        guard index < bakedTextureUris.count, !bakedTextureUris[index].isEmpty else { return nil }
        let uri = bakedTextureUris[index]
        guard let file = folder.data(uri), file.count > 96, isKtx2(file), file.int32(at: 44) == 0,
              Int(file.int32(at: 20)) == sampler.width, Int(file.int32(at: 24)) == sampler.height,
              Int(file.int64(at: 88)) == sampler.width * sampler.height * 4,
              let level = file.region(Int(file.int64(at: 80)), sampler.width * sampler.height * 4) else {
            print("baked image \(uri) does not fit \(sampler.width)x\(sampler.height) RGBA8")
            return nil
        }
        return level
    }

    private func decodeLayer(_ sampler: SamplerSpec, _ index: Int) -> Data {
        let white = Data(repeating: 0xff, count: sampler.width * sampler.height * 4)
        guard index < textureUris.count, !textureUris[index].isEmpty else { return white }
        let uri = textureUris[index]
        guard let bytes = folder.data(uri) else {
            print("image missing: \(uri)")
            return white
        }
        guard let pixels = decodeRgba(bytes, width: sampler.width, height: sampler.height) else {
            print("image \(uri) does not decode to \(sampler.width)x\(sampler.height)")
            return white
        }
        return pixels
    }

    private func decodeRgba(_ bytes: Data, width: Int, height: Int) -> Data? {
        guard let source = CGImageSourceCreateWithData(bytes as CFData, nil),
              let image = CGImageSourceCreateImageAtIndex(source, 0, nil),
              image.width == width, image.height == height else { return nil }
        var pixels = [UInt8](repeating: 0, count: width * height * 4)
        let drawn = pixels.withUnsafeMutableBytes { raw -> Bool in
            guard let context = CGContext(data: raw.baseAddress, width: width, height: height, bitsPerComponent: 8, bytesPerRow: width * 4,
                                          space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return false }
            context.draw(image, in: CGRect(x: 0, y: 0, width: width, height: height))
            return true
        }
        guard drawn else { return nil }
        for pixel in stride(from: 0, to: pixels.count, by: 4) {
            let alpha = Int(pixels[pixel + 3])
            guard alpha > 0, alpha < 255 else { continue }
            for channel in 0..<3 { pixels[pixel + channel] = UInt8(min(255, (Int(pixels[pixel + channel]) * 255 + alpha / 2) / alpha)) }
        }
        return Data(pixels)
    }

    private func solidArray() -> OpaquePointer {
        let texture = skf_texture_create(engine, 1, 1, 1, 1, SKFTextureRGBA8, true, false)!
        let white: [UInt8] = [255, 255, 255, 255]
        white.withUnsafeBytes { skf_texture_set_image(engine, texture, 0, 0, 0, 0, 1, 1, 1, $0.baseAddress, 4, SKFTextureRGBA8) }
        everyTexture.append(texture)
        return texture
    }

    func close() {
        everyInstance.forEach { skf_instance_destroy(engine, $0) }
        everyTexture.forEach { skf_texture_destroy(engine, $0) }
        everyInstance.removeAll()
        everyTexture.removeAll()
    }
}

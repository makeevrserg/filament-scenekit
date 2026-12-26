import Foundation
import SceneKitFilament

internal final class MaterialLibrary {
    internal static let instanceColumns: Int = 4
    private static let componentsPerTexel: Int = 4
    internal static let texelBytes: Int = MemoryLayout<SIMD4<Float>>.stride
    internal static let translationColumn: Int = 3
    private static let vectorZIndex: Int = 2
    private static let vectorWIndex: Int = 3
    private static let constantVariants: [UInt32] = [
        UInt32(SKFVariantDirectionalLighting), UInt32(SKFVariantDynamicLighting), UInt32(SKFVariantFog)
    ]

    internal let runtime: SceneKitRuntime
    internal let engine: OpaquePointer
    internal let folder: SceneFolder
    private let paramsRoot: String
    internal let textureUris: [String]
    internal let bakedTextureUris: [String]
    internal let bakedAstcTextureUris: [String]
    private let compileVariants: CompileVariants
    private var materials: [String: OpaquePointer?] = [:]
    private var states: [String: MaterialState?] = [:]
    internal var imageArrays: [String: OpaquePointer] = [:]
    private var sharedInstances: [String: OpaquePointer?] = [:]
    private var everyInstance: [OpaquePointer] = []
    internal var everyTexture: [OpaquePointer] = []
    internal private(set) var failure: (any Error)?
    internal lazy var fallbackArray: OpaquePointer = solidArray()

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

    internal func hasMotionPass(_ id: String) -> Bool {
        let shaders: [String: String] = state(id)?.params.shaders ?? [:]
        return shaders["motionPass"] != nil && shaders["instanced"] != nil
    }

    internal func motionPassMaterial(_ id: String) -> OpaquePointer? {
        state(id).flatMap { resolveShader($0.params, kind: .motionPass, priority: SKFCompileHigh)?.material }
    }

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

    internal func setMotionUniforms(_ instance: OpaquePointer, _ values: [Float]) {
        guard skf_material_has_parameter(skf_instance_material(instance), "motion") else {
            return
        }
        values.withUnsafeBufferPointer { buffer in
            let count: Int = values.count / Self.componentsPerTexel
            skf_instance_set_float4_array(instance, "motion", buffer.baseAddress, count)
        }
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

        case .motionPass:
            [params.shaders["motionPass"]].compactMap(\.self)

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

    private func loadPackage(_ path: String) -> Data? {
        do {
            return try folder.materialPackage(path)
        } catch {
            print("\(error)")
            failure = failure ?? error
            return nil
        }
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
        let material: OpaquePointer? = runtime.resolveMaterial(key: "\(shaderRoot)/\(key)") { loadPackage(path) }
        if let material {
            compile(material, kind: kind, priority: priority)
        } else if failure == nil {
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

    internal func close() {
        everyInstance.forEach { skf_instance_destroy(engine, $0) }
        everyTexture.forEach { skf_texture_destroy(engine, $0) }
        everyInstance.removeAll()
        everyTexture.removeAll()
        states.values.forEach { $0?.uniforms.removeAll() }
    }

    deinit {}
}

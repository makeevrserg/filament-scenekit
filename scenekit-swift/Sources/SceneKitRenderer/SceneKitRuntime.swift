import Foundation
import SceneKitFilament

internal final class SceneKitRuntime {
    internal static let shared: SceneKitRuntime = .init()

    internal let engine: OpaquePointer
    internal lazy var isAstcSupported: Bool = skf_engine_astc_supported(engine)
    internal lazy var maxTextureSize: Int = .init(skf_engine_max_texture_size(engine))
    private var materials: [String: OpaquePointer] = [:]

    private init() {
        engine = skf_engine_create()
    }

    internal func resolveMaterial(key: String, load: () -> Data?) -> OpaquePointer? {
        if let material = materials[key] {
            return material
        }
        guard let payload = load() else {
            return nil
        }
        let material: OpaquePointer? = payload.withUnsafeBytes { bytes in
            skf_material_create(engine, bytes.baseAddress, bytes.count)
        }
        if let material {
            materials[key] = material
        }
        return material
    }

    deinit {
        materials.values.forEach { skf_material_destroy(engine, $0) }
        skf_engine_destroy(engine)
    }
}

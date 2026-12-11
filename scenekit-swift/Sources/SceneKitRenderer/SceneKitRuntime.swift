import Foundation
import SceneKitFilament

public final class SceneKitRuntime {
    public static let shared = SceneKitRuntime()

    let engine: OpaquePointer
    private var materials: [String: OpaquePointer] = [:]
    lazy var isAstcSupported: Bool = skf_engine_astc_supported(engine)
    lazy var maxTextureSize: Int = Int(skf_engine_max_texture_size(engine))

    public init() {
        engine = skf_engine_create()
    }

    func resolveMaterial(key: String, load: () -> Data?) -> OpaquePointer? {
        if let material = materials[key] { return material }
        guard let payload = load() else { return nil }
        let material = payload.withUnsafeBytes { skf_material_create(engine, $0.baseAddress, $0.count) }
        if let material { materials[key] = material }
        return material
    }

    deinit {
        materials.values.forEach { skf_material_destroy(engine, $0) }
        skf_engine_destroy(engine)
    }
}

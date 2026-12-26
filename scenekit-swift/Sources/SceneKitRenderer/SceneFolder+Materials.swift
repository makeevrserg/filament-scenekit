import Foundation
import SceneKitFilament

extension SceneFolder {
    internal func materialPackage(_ path: String) throws -> Data? {
        guard let package = data(path) else {
            return nil
        }
        let fault: SKFMaterialFault = package.withUnsafeBytes { bytes in
            skf_material_find_fault(bytes.baseAddress, bytes.count)
        }
        switch fault {
        case SKFMaterialUsable:
            return package

        case SKFMaterialWithoutMetal:
            throw SceneLoadError.materialUnusable(path: path, reason: "has no Metal shaders")

        case SKFMaterialOtherVersion:
            throw SceneLoadError.materialUnusable(
                path: path,
                reason: "was compiled by the matc of another Filament release"
            )

        default:
            throw SceneLoadError.materialUnusable(path: path, reason: "is damaged")
        }
    }
}

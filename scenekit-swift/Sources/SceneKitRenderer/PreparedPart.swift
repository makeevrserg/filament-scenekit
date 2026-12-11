import Foundation
import SceneKitFilament

internal struct PreparedPart {
    internal let count: Int
    internal let positions: Data
    internal let quats: Data
    internal let colors: Data
    internal let uvs: Data
    internal let indices: [UInt32]
    internal let box: SKFBox
    internal let materialId: String?
    internal let data: PartData
}

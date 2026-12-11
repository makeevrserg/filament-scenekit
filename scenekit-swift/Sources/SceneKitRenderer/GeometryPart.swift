import SceneKitFilament

internal struct GeometryPart {
    internal let vertices: OpaquePointer
    internal let indices: OpaquePointer
    internal let box: SKFBox
    internal let materialId: String?
    internal let data: PartData
}

import Foundation
import SceneKitFilament

internal enum MeshMath {
    private static let minimumHalfExtent: Float = 1e-3
    private static let half: Float = 0.5

    internal static func orientation(
        positions: [Float],
        normals: [Float],
        uvs: [Float],
        tangents: [Float],
        indices: [UInt32]
    ) -> Data {
        let count: Int = positions.count / VertexLayout.positionComponents
        var quats: [Int16] = .init(repeating: 0, count: count * VertexLayout.orientationComponents)
        let usableUvs: [Float] = uvs.count >= count * VertexLayout.uvComponents ? uvs : []
        let usableNormals: [Float] = normals.count >= count * VertexLayout.positionComponents ? normals : []
        let usableTangents: [Float] = tangents.count >= count * VertexLayout.orientationComponents ? tangents : []
        let triangles: Int = indices.count / VertexLayout.triangleCorners
        positions.withUnsafeBufferPointer { positionPointer in
            indices.withUnsafeBufferPointer { indexPointer in
                optionalPointer(usableNormals) { normalPointer in
                    optionalPointer(usableUvs) { uvPointer in
                        optionalPointer(usableTangents) { tangentPointer in
                            quats.withUnsafeMutableBufferPointer { out in
                                skf_orientation(
                                    UInt32(count),
                                    positionPointer.baseAddress,
                                    normalPointer,
                                    uvPointer,
                                    tangentPointer,
                                    indexPointer.baseAddress,
                                    triangles,
                                    out.baseAddress
                                )
                            }
                        }
                    }
                }
            }
        }
        return quats.withUnsafeBufferPointer { Data(buffer: $0) }
    }

    internal static func box(_ bounds: [Float]) -> SKFBox {
        box(
            lower: SIMD3(bounds.prefix(VertexLayout.positionComponents)),
            upper: SIMD3(bounds.suffix(VertexLayout.positionComponents)),
            minimumHalfExtent: minimumHalfExtent
        )
    }

    internal static func box(
        lower: SIMD3<Float>,
        upper: SIMD3<Float>,
        minimumHalfExtent: Float
    ) -> SKFBox {
        let center: SIMD3<Float> = (lower + upper) * half
        let extent: SIMD3<Float> = pointwiseMax((upper - lower) * half, SIMD3(repeating: minimumHalfExtent))
        return SKFBox(cx: center.x, cy: center.y, cz: center.z, hx: extent.x, hy: extent.y, hz: extent.z)
    }

    internal static func boundingBox(_ positions: UnsafeBufferPointer<Float>) -> [Float] {
        var lower: [Float] = .init(repeating: .greatestFiniteMagnitude, count: VertexLayout.positionComponents)
        var upper: [Float] = .init(repeating: -.greatestFiniteMagnitude, count: VertexLayout.positionComponents)
        for (index, value) in positions.enumerated() {
            let axis: Int = index % VertexLayout.positionComponents
            lower[axis] = min(lower[axis], value)
            upper[axis] = max(upper[axis], value)
        }
        return lower + upper
    }

    private static func optionalPointer<Result>(
        _ values: [Float],
        _ body: (UnsafePointer<Float>?) -> Result
    ) -> Result {
        guard !values.isEmpty else {
            return body(nil)
        }
        return values.withUnsafeBufferPointer { body($0.baseAddress) }
    }
}

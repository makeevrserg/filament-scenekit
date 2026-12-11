@testable import SceneKitRenderer
import XCTest

internal final class MaterialParamsTests: XCTestCase {
    internal func testLoadsFractionalUniformsAndPreservesTextureIndexOrder() throws {
        let bytes: Data = .init("""
        {
            "uniforms": [{"name":"value","default":[0.1,2.5]}],
            "samplers": [{"name":"image","width":64,"height":32,"textures":[3,0,3]}]
        }
        """.utf8)
        let json: [String: Any] = try XCTUnwrap(JSONSerialization.jsonObject(with: bytes) as? [String: Any])
        let params: MaterialParams = .init(json: json)

        XCTAssertEqual(params.uniforms.first?.initial, [0.1, 2.5])
        XCTAssertEqual(params.samplers.first?.width, 64)
        XCTAssertEqual(params.samplers.first?.height, 32)
        XCTAssertEqual(params.samplers.first?.textures, [3, 0, 3])
    }

    deinit {}
}

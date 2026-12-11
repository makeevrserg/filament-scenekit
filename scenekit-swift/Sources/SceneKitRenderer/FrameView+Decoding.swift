import Foundation
import SceneKitCore
import SwiftProtobuf

extension FrameView {
    internal var dataBuffer: UnsafeRawBufferPointer {
        UnsafeRawBufferPointer(start: UnsafeRawPointer(bitPattern: UInt(dataAddress)), count: Int(dataLength))
    }

    internal func decodeFrame() throws -> Sceneapi_V1_Frame {
        guard let message = UnsafeMutableRawPointer(bitPattern: UInt(messageAddress)) else {
            return Sceneapi_V1_Frame()
        }
        let bytes: Data = .init(bytesNoCopy: message, count: Int(messageLength), deallocator: .none)
        return try Sceneapi_V1_Frame(serializedBytes: bytes)
    }
}

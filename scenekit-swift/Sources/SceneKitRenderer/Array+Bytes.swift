import Foundation

extension Array where Element == Float {
    internal var bytes: Data { withUnsafeBufferPointer { Data(buffer: $0) } }
}

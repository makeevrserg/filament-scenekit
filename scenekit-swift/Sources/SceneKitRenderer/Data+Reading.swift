import Foundation

extension Data {
    internal func floats() -> [Float] {
        values(Float.self)
    }

    internal func uint32s() -> [UInt32] {
        values(UInt32.self)
    }

    internal func int32(at offset: Int) -> Int32 {
        withUnsafeBytes { $0.loadUnaligned(fromByteOffset: offset, as: Int32.self) }
    }

    internal func int64(at offset: Int) -> Int64 {
        withUnsafeBytes { $0.loadUnaligned(fromByteOffset: offset, as: Int64.self) }
    }

    internal func float(at offset: Int) -> Float {
        withUnsafeBytes { $0.loadUnaligned(fromByteOffset: offset, as: Float.self) }
    }

    internal func region(_ offset: Int, _ length: Int) -> Data? {
        guard offset >= 0, length >= 0, offset + length <= count else {
            return nil
        }
        return subdata(in: startIndex + offset..<startIndex + offset + length)
    }

    private func values<Value>(_ type: Value.Type) -> [Value] {
        let size: Int = MemoryLayout<Value>.size
        return withUnsafeBytes { raw in
            (0..<raw.count / size).map { raw.loadUnaligned(fromByteOffset: $0 * size, as: type) }
        }
    }
}

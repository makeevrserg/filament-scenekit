internal enum EmbedError: Error, CustomStringConvertible {
    case argumentMissing(String)
    case bufferSize(expected: Int, actual: Int)
    case metalUnavailable
    case stepInvalid(Float)

    internal var description: String {
        switch self {
        case let .argumentMissing(name):
            "no \(name) was passed"

        case let .bufferSize(expected, actual):
            "the frame needs a buffer of \(expected) bytes, not \(actual)"

        case .metalUnavailable:
            "this Mac has no Metal device"

        case let .stepInvalid(seconds):
            "a step of \(seconds) seconds is not possible"
        }
    }
}

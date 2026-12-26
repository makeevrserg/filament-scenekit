internal enum FrameError: Error, CustomStringConvertible {
    case notDrawn
    case sizeUnsupported(width: Int, height: Int, largest: Int)

    internal var description: String {
        switch self {
        case .notDrawn:
            "Filament did not draw the frame"

        case let .sizeUnsupported(width, height, largest):
            "a \(width)x\(height) frame is not possible: each side is 1 to \(largest) pixels"
        }
    }
}

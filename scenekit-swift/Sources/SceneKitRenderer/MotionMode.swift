import Foundation

internal enum MotionMode {
    case cpu
    case pass
    case vertex

    internal static let current: Self =
        switch ProcessInfo.processInfo.environment["SCENEKIT_MOTION"] {
        case "cpu":
            .cpu

        case "vertex":
            .vertex

        default:
            .pass
        }
}

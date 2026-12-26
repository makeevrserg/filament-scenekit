import Foundation

internal final class LastError {
    private static let key: String = "scenekit.embed.last-error"

    internal static var message: UnsafePointer<CChar>? {
        (Thread.current.threadDictionary[key] as? LastError).map { UnsafePointer($0.text) }
    }

    private let text: UnsafeMutablePointer<CChar>

    private init(_ message: String) {
        text = strdup(message)
    }

    internal static func update(_ error: (any Error)?) {
        Thread.current.threadDictionary[key] = error.map { LastError("\($0)") }
    }

    deinit {
        free(text)
    }
}

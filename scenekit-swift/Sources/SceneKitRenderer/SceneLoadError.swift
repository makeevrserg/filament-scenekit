import Foundation

internal enum SceneLoadError: Error, CustomStringConvertible {
    case manifestMissing(URL)
    case materialUnusable(path: String, reason: String)

    internal var description: String {
        switch self {
        case let .manifestMissing(url):
            "no manifest.json or packed/manifest.json in \(url.path)"

        case let .materialUnusable(path, reason):
            "material \(path) \(reason)"
        }
    }
}

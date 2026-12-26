import Foundation

internal enum SceneLoadError: Error, CustomStringConvertible {
    case manifestMissing(URL)

    internal var description: String {
        switch self {
        case let .manifestMissing(url):
            "no manifest.json or packed/manifest.json in \(url.path)"
        }
    }
}

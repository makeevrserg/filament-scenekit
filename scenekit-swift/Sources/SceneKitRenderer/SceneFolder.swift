import Foundation

/// A folder exported by the scene tool: `manifest.json` or `packed/manifest.json` plus its assets.
public struct SceneFolder {
    /// The folder location on disk.
    public let url: URL

    internal var name: String { url.lastPathComponent }

    /// Wraps the folder at `url`; nothing is read until the scene loads.
    public init(url: URL) {
        self.url = url
    }

    internal func exists(_ path: String) -> Bool {
        FileManager.default.fileExists(atPath: url.appendingPathComponent(path).path)
    }

    internal func data(_ path: String) -> Data? {
        try? Data(contentsOf: url.appendingPathComponent(path), options: .mappedIfSafe)
    }
}

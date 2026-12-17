import Foundation

internal struct BundledScene: Identifiable {
    private static let folderName: String = "Scenes"
    private static let sceneExtension: String = "sks"

    internal let name: String
    internal let path: String
    internal let byteCount: Int64

    internal var id: String { name }

    internal static func all() -> [Self] {
        guard let folder: URL = Bundle.main.url(forResource: folderName, withExtension: nil) else {
            return []
        }
        let keys: [URLResourceKey] = [.fileSizeKey]
        let manager: FileManager = .default
        let files: [URL] = (try? manager.contentsOfDirectory(at: folder, includingPropertiesForKeys: keys)) ?? []
        return files
            .filter { $0.pathExtension == sceneExtension }
            .map { file in
                let size: Int = (try? file.resourceValues(forKeys: Set(keys)).fileSize) ?? 0
                return Self(name: file.lastPathComponent, path: file.path, byteCount: Int64(size))
            }
            .sorted { $0.name < $1.name }
    }
}

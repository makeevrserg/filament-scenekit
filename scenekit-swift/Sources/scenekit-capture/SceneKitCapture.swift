import Foundation
import ImageIO
import SceneKitRenderer
import UniformTypeIdentifiers

@main
internal enum SceneKitCapture {
    private static let usageExitCode: Int32 = 2
    private static let framesPerSecond: Float = 60

    internal static func main() async {
        var arguments: IndexingIterator<ArraySlice<String>> = CommandLine.arguments.dropFirst().makeIterator()
        guard
            let folder = arguments.next(),
            let prefix = arguments.next(),
            let width = arguments.next().flatMap(Int.init),
            let height = arguments.next().flatMap(Int.init),
            width > 0,
            height > 0,
            UInt32(exactly: width) != nil,
            UInt32(exactly: height) != nil
        else {
            usage()
        }
        let frames: Set<Int> = Set(IteratorSequence(arguments).compactMap(Int.init))
        guard let lastFrame = frames.max(), lastFrame >= 0 else {
            usage()
        }
        do {
            let scene: SceneKitScene = try await SceneKitScene(folder: URL(fileURLWithPath: folder))
            for frame in 0...lastFrame {
                await scene.step(seconds: 1 / framesPerSecond)
                guard frames.contains(frame), let image = await scene.captureFrame(width: width, height: height) else {
                    continue
                }
                let url: URL = .init(fileURLWithPath: "\(prefix)-\(frame).png")
                try write(image, to: url)
                print("wrote \(url.path)")
            }
        } catch {
            print("\(error)")
            exit(1)
        }
    }

    private static func usage() -> Never {
        print("usage: scenekit-capture <scene folder> <out prefix> <width> <height> <frame>...")
        exit(usageExitCode)
    }

    private static func write(_ image: CGImage, to url: URL) throws {
        guard
            let destination = CGImageDestinationCreateWithURL(url as CFURL, UTType.png.identifier as CFString, 1, nil)
        else {
            throw CocoaError(.fileWriteUnknown, userInfo: [NSFilePathErrorKey: url.path])
        }
        CGImageDestinationAddImage(destination, image, nil)
        guard CGImageDestinationFinalize(destination) else {
            throw CocoaError(.fileWriteUnknown, userInfo: [NSFilePathErrorKey: url.path])
        }
    }
}

import Foundation
import ImageIO
import SceneKitRenderer
import UniformTypeIdentifiers

let arguments = CommandLine.arguments
guard arguments.count >= 6 else {
    print("usage: scenekit-capture <scene folder> <out prefix> <width> <height> <frame>...")
    exit(2)
}
let width = Int(arguments[3])!
let height = Int(arguments[4])!
let frames = Set(arguments[5...].compactMap { Int($0) })
MainActor.assumeIsolated {
    do {
        let scene = try SceneKitScene(folder: URL(fileURLWithPath: arguments[1]))
        for frame in 0...(frames.max() ?? 0) {
            scene.step(seconds: 1.0 / 60)
            guard frames.contains(frame), let image = scene.captureFrame(width: width, height: height) else { continue }
            let url = URL(fileURLWithPath: "\(arguments[2])-\(frame).png")
            let destination = CGImageDestinationCreateWithURL(url as CFURL, UTType.png.identifier as CFString, 1, nil)!
            CGImageDestinationAddImage(destination, image, nil)
            CGImageDestinationFinalize(destination)
            print("wrote \(url.path)")
        }
    } catch {
        print("\(error)")
        exit(1)
    }
}

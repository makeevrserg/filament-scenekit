import Foundation
import CoreGraphics
import QuartzCore
import SceneKitFilament

@MainActor
public final class SceneKitScene {
    public let bindings: [BindingSpec]
    public private(set) var isPlaying = false
    let stage: SceneStage
    private let renderer: SceneRenderer
    private var lastStepTime: CFTimeInterval = 0

    public init(folder: URL) throws {
        stage = SceneStage(runtime: .shared)
        do {
            renderer = try SceneRenderer(stage: stage, folder: SceneFolder(url: folder))
        } catch {
            stage.close()
            throw error
        }
        bindings = renderer.bindingSpecs
    }

    public func play() {
        isPlaying = true
    }

    public func pause() {
        isPlaying = false
    }

    public func reset() {
        renderer.restart()
        lastStepTime = 0
    }

    public func setBinding(_ name: String, _ value: BindingValue) {
        renderer.setBinding(name, value)
    }

    public func fire(_ name: String) {
        renderer.fire(name)
    }

    func advance(to time: CFTimeInterval) {
        let previous = lastStepTime
        lastStepTime = isPlaying ? time : 0
        let step: Float
        if !isPlaying {
            step = 0
        } else if previous == 0 {
            step = 1.0 / 60
        } else {
            step = Float(min(max(time - previous, 0), 0.25))
        }
        renderer.step(step)
    }

    func draw(into swapChain: OpaquePointer, width: Int, height: Int) {
        stage.setViewport(width: width, height: height)
        guard stage.isStale else { return }
        if skf_stage_render(stage.stage, swapChain, 0) { stage.isStale = false }
    }

    deinit {
        let renderer = renderer
        let stage = stage
        if Thread.isMainThread {
            renderer.close()
            stage.close()
        } else {
            DispatchQueue.main.async {
                renderer.close()
                stage.close()
            }
        }
    }
}

extension SceneKitScene {
    public func step(seconds: Float) {
        renderer.step(seconds)
    }

    public func captureFrame(width: Int, height: Int) -> CGImage? {
        stage.setViewport(width: width, height: height)
        var pixels = [UInt8](repeating: 0, count: width * height * 4)
        let captured = pixels.withUnsafeMutableBufferPointer { skf_stage_capture(stage.stage, UInt32(width), UInt32(height), $0.baseAddress) }
        stage.isStale = true
        guard captured else { return nil }
        var flipped = [UInt8](repeating: 0, count: pixels.count)
        let row = width * 4
        for y in 0..<height {
            flipped.replaceSubrange(y * row..<(y + 1) * row, with: pixels[(height - 1 - y) * row..<(height - y) * row])
        }
        guard let provider = CGDataProvider(data: Data(flipped) as CFData) else { return nil }
        return CGImage(width: width, height: height, bitsPerComponent: 8, bitsPerPixel: 32, bytesPerRow: row,
                       space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.noneSkipLast.rawValue),
                       provider: provider, decode: nil, shouldInterpolate: false, intent: .defaultIntent)
    }
}

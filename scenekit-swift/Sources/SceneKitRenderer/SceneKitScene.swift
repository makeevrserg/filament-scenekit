import Foundation
import CoreGraphics
import QuartzCore
import SceneKitFilament

@MainActor
public final class SceneKitScene {
    public let bindings: [BindingSpec]
    public private(set) var isPlaying = false
    public var targetFps: Int? {
        didSet {
            let fps = targetFps.flatMap { $0 > 0 ? $0 : nil }
            post { $0.targetFps = fps }
        }
    }
    let core: SceneCore

    public init(folder: URL) async throws {
        core = try await RenderLane.shared.run { Result { try SceneCore(folder: folder) } }.get()
        bindings = core.renderer.bindingSpecs
    }

    public func play() {
        isPlaying = true
        post { $0.isPlaying = true }
    }

    public func pause() {
        isPlaying = false
        post { $0.isPlaying = false }
    }

    public func reset() {
        post { $0.reset() }
    }

    public func setBinding(_ name: String, _ value: BindingValue) {
        post { $0.renderer.setBinding(name, value) }
    }

    public func fire(_ name: String) {
        post { $0.renderer.fire(name) }
    }

    public func step(seconds: Float) async {
        let core = core
        await RenderLane.shared.run { core.renderer.step(seconds) }
    }

    public func captureFrame(width: Int, height: Int) async -> CGImage? {
        let core = core
        return await RenderLane.shared.run { core.capture(width: width, height: height) }
    }

    private func post(_ block: @escaping (SceneCore) -> Void) {
        let core = core
        RenderLane.shared.post { block(core) }
    }

    deinit {
        let core = core
        RenderLane.shared.post { core.close() }
    }
}

final class SceneCore {
    let stage: SceneStage
    let renderer: SceneRenderer
    var isPlaying = false
    var targetFps: Int?
    private var lastStepTime: CFTimeInterval = 0
    private var isClosed = false
    private var hasPresented = false

    init(folder: URL) throws {
        stage = SceneStage(runtime: .shared)
        do {
            renderer = try SceneRenderer(stage: stage, folder: SceneFolder(url: folder))
        } catch {
            stage.close()
            throw error
        }
    }

    func reset() {
        renderer.restart()
        lastStepTime = 0
    }

    func resumeDisplay() {
        lastStepTime = 0
        stage.isStale = true
    }

    @discardableResult
    func advance(to time: CFTimeInterval) -> Float {
        guard !isClosed else { return 0 }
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
        return step
    }

    func draw(into swapChain: OpaquePointer, width: Int, height: Int) {
        guard !isClosed else { return }
        stage.setViewport(width: width, height: height)
        if stage.isStale, skf_stage_render(stage.stage, swapChain, 0) {
            stage.isStale = false
            hasPresented = true
        }
        if hasPresented { renderer.buildDeferred() }
    }

    func capture(width: Int, height: Int) -> CGImage? {
        guard !isClosed else { return nil }
        stage.setViewport(width: width, height: height)
        var pixels = [UInt8](repeating: 0, count: width * height * 4)
        let captured = pixels.withUnsafeMutableBufferPointer { skf_stage_capture(stage.stage, UInt32(width), UInt32(height), $0.baseAddress) }
        stage.isStale = true
        guard captured else { return nil }
        renderer.buildDeferred()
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

    func close() {
        guard !isClosed else { return }
        isClosed = true
        renderer.close()
        stage.close()
    }
}

import CoreGraphics
import Foundation
import SceneKitFilament

internal final class SceneCore {
    private static let firstFrameRate: Float = 60
    private static let maxStep: CFTimeInterval = 0.25
    private static let bytesPerPixel: Int = 4
    private static let bitsPerComponent: Int = 8
    private static let bitsPerPixel: Int = 32

    internal let stage: SceneStage
    internal let renderer: SceneRenderer
    internal var isPlaying: Bool = false {
        didSet { isDirty = true }
    }
    internal var isDirty: Bool = false {
        didSet {
            if isDirty { onWake?() }
        }
    }
    internal var onWake: (() -> Void)?
    internal var targetFps: Int?
    private var lastStepTime: CFTimeInterval = 0
    private var isClosed: Bool = false
    private var hasPresented: Bool = false

    internal init(folder: URL) throws {
        stage = SceneStage(runtime: .shared)
        do {
            renderer = try SceneRenderer(stage: stage, folder: SceneFolder(url: folder))
        } catch {
            stage.close()
            throw error
        }
    }

    internal func reset() {
        renderer.restart()
        lastStepTime = 0
        isDirty = true
    }

    internal func selectSlot(_ slotId: String) {
        guard renderer.selectSlot(slotId) else {
            return
        }
        lastStepTime = 0
        stage.isStale = true
        onWake?()
    }

    internal func dropSlot(_ slotId: String) {
        guard renderer.dropSlot(slotId) else {
            return
        }
        lastStepTime = 0
        stage.isStale = true
        onWake?()
    }

    internal func resumeDisplay() {
        lastStepTime = 0
        stage.isStale = true
    }

    @discardableResult
    internal func advance(to time: CFTimeInterval) -> Float {
        guard !isClosed else {
            return 0
        }
        if !isPlaying, !isDirty {
            lastStepTime = 0
            return 0
        }
        let previous: CFTimeInterval = lastStepTime
        lastStepTime = isPlaying ? time : 0
        let step: Float
        if !isPlaying {
            step = 0
        } else if previous == 0 {
            step = 1 / Self.firstFrameRate
        } else {
            step = Float(min(max(time - previous, 0), Self.maxStep))
        }
        renderer.step(step)
        isDirty = stage.isStale
        return step
    }

    internal func draw(into swapChain: OpaquePointer, width: Int, height: Int) {
        guard !isClosed else {
            return
        }
        stage.setViewport(width: width, height: height)
        if stage.isStale {
            if skf_stage_render(stage.stage, swapChain, 0) {
                stage.isStale = false
                hasPresented = true
                renderer.stats.framesDrawn += 1
            } else {
                renderer.stats.framesDroppedByGpu += 1
            }
        }
        if hasPresented {
            renderer.buildDeferred()
        }
    }

    internal func capture(width: Int, height: Int) -> CGImage? {
        guard !isClosed else {
            return nil
        }
        stage.setViewport(width: width, height: height)
        let row: Int = width * Self.bytesPerPixel
        var pixels: [UInt8] = .init(repeating: 0, count: row * height)
        let captured: Bool = pixels.withUnsafeMutableBufferPointer { buffer in
            skf_stage_capture(stage.stage, UInt32(width), UInt32(height), buffer.baseAddress)
        }
        stage.isStale = true
        isDirty = true
        guard captured else {
            return nil
        }
        renderer.buildDeferred()
        var flipped: [UInt8] = .init(repeating: 0, count: pixels.count)
        for line in 0..<height {
            let source: Range<Int> = (height - 1 - line) * row..<(height - line) * row
            flipped.replaceSubrange(line * row..<(line + 1) * row, with: pixels[source])
        }
        guard
            let provider = CGDataProvider(data: Data(flipped) as CFData),
            let space = CGColorSpace(name: CGColorSpace.sRGB)
        else {
            return nil
        }
        return CGImage(
            width: width,
            height: height,
            bitsPerComponent: Self.bitsPerComponent,
            bitsPerPixel: Self.bitsPerPixel,
            bytesPerRow: row,
            space: space,
            bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.noneSkipLast.rawValue),
            provider: provider,
            decode: nil,
            shouldInterpolate: false,
            intent: .defaultIntent
        )
    }

    internal func close() {
        guard !isClosed else {
            return
        }
        isClosed = true
        renderer.close()
        stage.close()
    }

    deinit {}
}

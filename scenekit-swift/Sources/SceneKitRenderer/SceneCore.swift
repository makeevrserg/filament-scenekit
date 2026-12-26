import CoreGraphics
import Foundation
import SceneKitFilament

package final class SceneCore {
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
    internal var isDirty: Bool = true {
        didSet {
            if isDirty { onWake?() }
        }
    }
    internal var onWake: (() -> Void)?
    internal var targetFps: Int?
    private var lastStepTime: CFTimeInterval = 0
    private var isClosed: Bool = false
    private var hasPresented: Bool = false

    package init(folder: URL) throws {
        stage = SceneStage(runtime: .shared)
        do {
            renderer = try SceneRenderer(stage: stage, folder: SceneFolder(url: folder))
        } catch {
            stage.close()
            throw error
        }
        do {
            try checkMaterials()
        } catch {
            close()
            throw error
        }
    }

    internal func reset() {
        renderer.restart()
        lastStepTime = 0
        isDirty = true
    }

    internal func resumeDisplay() {
        lastStepTime = 0
        isDirty = true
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

    internal func capturePixels(width: Int, height: Int) throws -> [UInt8] {
        guard !isClosed else {
            throw FrameError.notDrawn
        }
        stage.setViewport(width: width, height: height)
        renderer.generatedMeshes.forEach { $0.finishNow() }
        var pixels: [UInt8] = .init(repeating: 0, count: width * height * Self.bytesPerPixel)
        let captured: Bool = pixels.withUnsafeMutableBufferPointer { buffer in
            skf_stage_capture(stage.stage, UInt32(width), UInt32(height), buffer.baseAddress)
        }
        stage.isStale = true
        isDirty = true
        guard captured else {
            throw FrameError.notDrawn
        }
        renderer.buildDeferred()
        return pixels
    }

    internal func capture(width: Int, height: Int) -> CGImage? {
        guard
            let pixels = try? capturePixels(width: width, height: height),
            let provider = CGDataProvider(data: Data(pixels) as CFData),
            let space = CGColorSpace(name: CGColorSpace.sRGB)
        else {
            return nil
        }
        return CGImage(
            width: width,
            height: height,
            bitsPerComponent: Self.bitsPerComponent,
            bitsPerPixel: Self.bitsPerPixel,
            bytesPerRow: width * Self.bytesPerPixel,
            space: space,
            bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.noneSkipLast.rawValue),
            provider: provider,
            decode: nil,
            shouldInterpolate: false,
            intent: .defaultIntent
        )
    }

    package func close() {
        guard !isClosed else {
            return
        }
        isClosed = true
        renderer.close()
        stage.close()
    }

    deinit {}
}

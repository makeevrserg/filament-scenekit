import Foundation
import Metal
import SceneKitRenderer

private enum EmbedAbi {
    static let version: UInt32 = 2
    static let bytesPerPixel: Int = 4
    static let success: Int32 = 0
    static let failure: Int32 = -1
}

private func runOnLane(_ action: @escaping () throws -> Void) -> Int32 {
    var caught: (any Error)?
    RenderLane.shared.runAndWait {
        do {
            try action()
        } catch {
            caught = error
        }
    }
    LastError.update(caught)
    return caught == nil ? EmbedAbi.success : EmbedAbi.failure
}

private func borrow(_ scene: UnsafeMutableRawPointer?) throws -> SceneCore {
    guard let scene else {
        throw EmbedError.argumentMissing("scene")
    }
    return Unmanaged<SceneCore>.fromOpaque(scene).takeUnretainedValue()
}

private func read(_ text: UnsafePointer<CChar>?, _ name: String) throws -> String {
    guard let text else {
        throw EmbedError.argumentMissing(name)
    }
    return String(cString: text)
}

/// The version of these C functions. It changes when a function changes, goes away, or is added and required.
@_cdecl("ske_abi_version")
public func skeAbiVersion() -> UInt32 { EmbedAbi.version }

/// The message of the last call on this thread when that call failed, else `NULL`.
///
/// The next call on this thread frees it.
@_cdecl("ske_last_error")
public func skeLastError() -> UnsafePointer<CChar>? { LastError.message }

/// Loads the scene exported to `folder`. Returns `NULL` when it fails.
@_cdecl("ske_scene_create")
public func skeSceneCreate(_ folder: UnsafePointer<CChar>?) -> UnsafeMutableRawPointer? {
    var scene: UnsafeMutableRawPointer?
    _ = runOnLane {
        let path: String = try read(folder, "folder")
        guard MTLCreateSystemDefaultDevice() != nil else {
            throw EmbedError.metalUnavailable
        }
        let core: SceneCore = try SceneCore(folder: URL(fileURLWithPath: path))
        scene = Unmanaged.passRetained(core).toOpaque()
    }
    return scene
}

/// Frees a scene of ``skeSceneCreate(_:)``. Does nothing for `NULL`.
@_cdecl("ske_scene_destroy")
public func skeSceneDestroy(_ scene: UnsafeMutableRawPointer?) {
    guard let scene else {
        return
    }
    let core: SceneCore = Unmanaged<SceneCore>.fromOpaque(scene).takeRetainedValue()
    _ = runOnLane { core.close() }
}

/// Sets a bool binding. Returns 0, or -1 when the scene refuses it.
@_cdecl("ske_scene_set_bool")
public func skeSceneSetBool(_ scene: UnsafeMutableRawPointer?, _ name: UnsafePointer<CChar>?, _ value: Bool) -> Int32 {
    runOnLane { try borrow(scene).setBinding(read(name, "binding name"), .bool(value)) }
}

/// Sets a number binding. Returns 0, or -1 when the scene refuses it.
@_cdecl("ske_scene_set_number")
public func skeSceneSetNumber(
    _ scene: UnsafeMutableRawPointer?,
    _ name: UnsafePointer<CChar>?,
    _ value: Double
) -> Int32 {
    runOnLane { try borrow(scene).setBinding(read(name, "binding name"), .number(value)) }
}

/// Sets a text or enum binding. Returns 0, or -1 when the scene refuses it.
@_cdecl("ske_scene_set_text")
public func skeSceneSetText(
    _ scene: UnsafeMutableRawPointer?,
    _ name: UnsafePointer<CChar>?,
    _ value: UnsafePointer<CChar>?
) -> Int32 {
    runOnLane { try borrow(scene).setBinding(read(name, "binding name"), .text(read(value, "binding value"))) }
}

/// Advances the scene by `seconds`. Returns 0, or -1 when it fails.
@_cdecl("ske_scene_step")
public func skeSceneStep(_ scene: UnsafeMutableRawPointer?, _ seconds: Float) -> Int32 {
    runOnLane {
        guard seconds.isFinite, seconds >= 0 else {
            throw EmbedError.stepInvalid(seconds)
        }
        try borrow(scene).step(seconds: seconds)
    }
}

/// Fires a trigger; the next step runs it. Returns 0, or -1 when the scene refuses it.
@_cdecl("ske_scene_fire")
public func skeSceneFire(_ scene: UnsafeMutableRawPointer?, _ name: UnsafePointer<CChar>?) -> Int32 {
    runOnLane { try borrow(scene).fireTrigger(read(name, "trigger name")) }
}

/// Draws the scene through this camera from now on, in place of its own camera.
///
/// `model` is the camera to world matrix: 16 floats, column by column, the camera looks along -Z. `projection` is
/// the matrix from the camera to clip space with z from -1 to 1: 16 doubles, column by column. `near` and `far` are
/// the distances of its clip planes. Returns 0, or -1 when a matrix is missing.
@_cdecl("ske_scene_set_camera")
public func skeSceneSetCamera(
    _ scene: UnsafeMutableRawPointer?,
    _ model: UnsafePointer<Float>?,
    _ projection: UnsafePointer<Double>?,
    _ near: Double,
    _ far: Double
) -> Int32 {
    runOnLane {
        guard let model, let projection else {
            throw EmbedError.argumentMissing("camera matrix")
        }
        let camera: ViewCamera = .init(
            model: Array(UnsafeBufferPointer(start: model, count: ViewCamera.matrixSize)),
            projection: Array(UnsafeBufferPointer(start: projection, count: ViewCamera.matrixSize)),
            near: near,
            far: far
        )
        try borrow(scene).setCamera(camera)
    }
}

/// Draws the scene into `rgba`: `width` * `height` * 4 bytes, RGBA8, sRGB, top row first.
///
/// The camera is the one of ``skeSceneSetCamera(_:_:_:_:_:)``, or the camera of the scene when none was set.
/// `length` is the size of `rgba` in bytes. Returns 0, or -1 when it fails.
@_cdecl("ske_scene_render")
public func skeSceneRender(
    _ scene: UnsafeMutableRawPointer?,
    _ width: UInt32,
    _ height: UInt32,
    _ rgba: UnsafeMutablePointer<UInt8>?,
    _ length: Int
) -> Int32 {
    runOnLane {
        guard let rgba else {
            throw EmbedError.argumentMissing("pixel buffer")
        }
        let expected: Int = Int(width) * Int(height) * EmbedAbi.bytesPerPixel
        guard length == expected else {
            throw EmbedError.bufferSize(expected: expected, actual: length)
        }
        let pixels: [UInt8] = try borrow(scene).renderPixels(width: Int(width), height: Int(height))
        rgba.update(from: pixels, count: pixels.count)
    }
}

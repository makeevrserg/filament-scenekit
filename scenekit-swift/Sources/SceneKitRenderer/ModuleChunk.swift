internal final class ModuleChunk {
    internal let entity: UInt32
    internal let rows: Int
    internal let texture: OpaquePointer
    internal let drawables: [Drawable]
    internal let pass: OpaquePointer?
    internal var inScene: Bool = false
    internal var basis: [UInt64] = []
    internal var basisRetryIn: Int = 0

    internal init(entity: UInt32, rows: Int, texture: OpaquePointer, drawables: [Drawable], pass: OpaquePointer?) {
        self.entity = entity
        self.rows = rows
        self.texture = texture
        self.drawables = drawables
        self.pass = pass
    }

    deinit {}
}

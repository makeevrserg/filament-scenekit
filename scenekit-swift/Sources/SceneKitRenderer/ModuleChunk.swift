internal final class ModuleChunk {
    internal let entity: UInt32
    internal let rows: Int
    internal let texture: OpaquePointer
    internal let drawables: [Drawable]
    internal var inScene: Bool = false
    internal var basis: [UInt64] = []
    internal var basisRetryIn: Int = 0

    internal init(entity: UInt32, rows: Int, texture: OpaquePointer, drawables: [Drawable]) {
        self.entity = entity
        self.rows = rows
        self.texture = texture
        self.drawables = drawables
    }

    deinit {}
}

internal final class ModuleInstances {
    internal let count: Int
    internal let datablock: UInt32?
    internal let motionWidth: Int
    internal var chunks: [ModuleChunk] = [] {
        didSet { didBuildChunks = true }
    }

    internal private(set) var didBuildChunks: Bool = false
    internal var revision: UInt64?
    internal var tableRevision: UInt64?
    internal var isCollapsed: Bool = false

    internal init(count: Int, datablock: UInt32?, motionWidth: Int) {
        self.count = count
        self.datablock = datablock
        self.motionWidth = motionWidth
    }

    deinit {}
}

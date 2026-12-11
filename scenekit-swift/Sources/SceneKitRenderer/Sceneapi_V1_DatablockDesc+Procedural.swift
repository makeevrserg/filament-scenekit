extension Sceneapi_V1_DatablockDesc {
    internal var hasProcedural: Bool {
        if case .procedural = source {
            return true
        }
        return false
    }
}

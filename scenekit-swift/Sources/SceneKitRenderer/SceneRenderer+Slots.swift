extension SceneRenderer {
    @discardableResult
    internal func selectSlot(_ slotId: String) -> Bool {
        guard core.selectSlot(slotId: slotId) else {
            return false
        }
        reapplyReplacedScene()
        return true
    }

    @discardableResult
    internal func dropSlot(_ slotId: String) -> Bool {
        guard core.dropSlot(slotId: slotId) else {
            return false
        }
        reapplyReplacedScene()
        return true
    }

    internal func reapplyReplacedScene() {
        guard let decoded = try? decode(core.frame()) else {
            return
        }
        frame = decoded
        generatedMeshes.forEach { $0.invalidate() }
        applyFrame()
    }
}

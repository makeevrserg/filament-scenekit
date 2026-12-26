extension SceneCore {
    internal func checkMaterials() throws {
        if let failure = renderer.materials.failure {
            throw failure
        }
    }

    package func setBinding(_ name: String, _ value: BindingValue) throws {
        try renderer.applyBinding(name, value)
        isDirty = true
    }

    package func fireTrigger(_ name: String) throws {
        try renderer.applyTrigger(name)
        isDirty = true
    }

    package func setCamera(_ camera: ViewCamera) {
        stage.setViewCamera(camera)
        isDirty = true
    }

    package func step(seconds: Float) throws {
        renderer.step(seconds)
        isDirty = true
        try checkMaterials()
    }

    package func renderPixels(width: Int, height: Int) throws -> [UInt8] {
        let largest: Int = stage.runtime.maxTextureSize
        guard (1...largest).contains(width), (1...largest).contains(height) else {
            throw FrameError.sizeUnsupported(width: width, height: height, largest: largest)
        }
        let pixels: [UInt8] = try capturePixels(width: width, height: height)
        try checkMaterials()
        return pixels
    }
}

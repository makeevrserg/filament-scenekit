package struct ViewCamera {
    package static let matrixSize: Int = 16

    internal let model: [Float]
    internal let projection: [Double]
    internal let near: Double
    internal let far: Double

    package init(model: [Float], projection: [Double], near: Double, far: Double) {
        self.model = model
        self.projection = projection
        self.near = near
        self.far = far
    }
}

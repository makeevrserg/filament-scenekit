internal enum PropertyRoute {
    case cameraFov
    case ignored
    case light(LightTarget, LightField)
    case materialOverride(MaterialUniform)
    case saturation
}

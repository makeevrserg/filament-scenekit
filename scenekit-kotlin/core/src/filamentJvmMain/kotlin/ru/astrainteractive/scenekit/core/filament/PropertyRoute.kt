package ru.astrainteractive.scenekit.core.filament

internal sealed interface PropertyRoute {
    data object Ignored : PropertyRoute

    data object Saturation : PropertyRoute

    data object CameraFov : PropertyRoute

    class MaterialOverride(val uniform: MaterialUniform) : PropertyRoute

    class Light(
        val target: LightTarget,
        val field: LightField,
    ) : PropertyRoute
}

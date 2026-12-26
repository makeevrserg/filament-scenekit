package ru.astrainteractive.scenekit.core.material.model

internal data class CompileVariants(
    val firstDirectional: Boolean,
    val firstExtraDirectional: Boolean,
    val firstDynamic: Boolean,
    val sceneDirectional: Boolean,
    val sceneExtraDirectional: Boolean,
    val sceneDynamic: Boolean,
    val receivesShadows: Boolean,
    val hasSsr: Boolean,
    val fallbackSceneMask: Int,
    val fallbackFirstFrameMask: Int,
) {
    val hasExtraSceneLighting: Boolean
        get() = sceneDirectional != firstDirectional ||
            sceneExtraDirectional != firstExtraDirectional ||
            sceneDynamic != firstDynamic
}

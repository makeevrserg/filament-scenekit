package ru.astrainteractive.scenekit.core.annotation

@RequiresOptIn(
    message = "Renderer API for the SceneKit platform view units; applications use their view modules instead",
    level = RequiresOptIn.Level.ERROR,
)
@Retention(AnnotationRetention.BINARY)
@Target(
    AnnotationTarget.CLASS,
    AnnotationTarget.PROPERTY,
)
public annotation class SceneKitPlatformApi

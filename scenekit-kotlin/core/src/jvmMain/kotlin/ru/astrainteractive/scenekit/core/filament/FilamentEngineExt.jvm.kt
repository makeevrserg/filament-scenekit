package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine
import com.google.android.filament.Material
import com.google.android.filament.Material.CompilerPriorityQueue
import com.google.android.filament.Renderer
import com.google.android.filament.View
import java.util.concurrent.Executor

internal actual fun Engine.flushPlatformPipelineCache() = Unit

internal actual fun Renderer.reclaimTransientMemory() = Unit

internal actual fun View.resetPlatformDynamicResolutionScale() = Unit

internal actual fun Engine.compileMaterialExact(
    priority: CompilerPriorityQueue,
    material: Material,
    view: View,
    directionalLighting: Boolean,
    extraDirectionalLights: Boolean,
    dynamicLighting: Boolean,
    shadowReceiver: Boolean,
    fallbackVariants: Int,
    executor: Executor?,
    callback: Runnable?,
) {
    material.compile(
        priority,
        fallbackVariants,
        executor,
        callback,
    )
}

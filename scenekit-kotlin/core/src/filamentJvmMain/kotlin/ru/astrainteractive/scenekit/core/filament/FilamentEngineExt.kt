package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine
import com.google.android.filament.Material
import com.google.android.filament.Material.CompilerPriorityQueue
import com.google.android.filament.Renderer
import com.google.android.filament.View
import java.util.concurrent.Executor

internal expect fun Engine.flushPlatformPipelineCache()

internal expect fun Renderer.reclaimTransientMemory()

internal expect fun View.resetPlatformDynamicResolutionScale()

internal expect fun Engine.compileMaterialExact(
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
)

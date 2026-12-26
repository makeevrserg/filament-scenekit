package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine
import com.google.android.filament.Engine.FeatureState
import com.google.android.filament.Material
import com.google.android.filament.Material.CompilerPriorityQueue
import com.google.android.filament.Renderer
import com.google.android.filament.View
import java.util.concurrent.Executor

private fun Boolean.toFeatureState(): FeatureState {
    return if (this) FeatureState.ENABLED else FeatureState.DISABLED
}

internal actual fun Engine.flushPlatformPipelineCache() {
    flushPipelineCache()
}

internal actual fun Renderer.reclaimTransientMemory() {
    skipFrame(0L, Renderer.SkipFrameHint.RECLAIM_MEMORY)
}

internal actual fun View.resetPlatformDynamicResolutionScale() {
    resetDynamicResolutionScale()
}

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
    compile(
        priority,
        material,
        view,
        directionalLighting.toFeatureState(),
        extraDirectionalLights.toFeatureState(),
        dynamicLighting.toFeatureState(),
        shadowReceiver.toFeatureState(),
        FeatureState.DISABLED,
        executor,
        callback,
    )
}

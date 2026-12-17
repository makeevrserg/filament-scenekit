package ru.astrainteractive.scenekit.appleui.di

import ru.astrainteractive.scenekit.appleui.displaylink.FrameTarget
import ru.astrainteractive.scenekit.appleui.view.SceneKitMetalView
import ru.astrainteractive.scenekit.core.di.SceneKitModule

public class SceneKitUiModule(sceneKitModule: SceneKitModule) {
    internal val frameTargetFactory: FrameTarget.Factory = FrameTarget.Factory { layer ->
        FrameTarget(
            layer = layer,
            target = sceneKitModule.targetFactory.invoke(layer),
            sceneFactory = sceneKitModule.sceneFactory,
        )
    }

    public val metalViewFactory: SceneKitMetalView.Factory = SceneKitMetalView.Factory {
        MetalViewModule(this@SceneKitUiModule).metalView
    }
}

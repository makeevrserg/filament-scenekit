package com.flipperdevices.scenekit.compose.scene.composable

import android.view.TextureView
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.viewinterop.AndroidView
import com.flipperdevices.scenekit.core.scene.SceneKitScene
import com.flipperdevices.scenekit.core.scene.attach
import com.flipperdevices.scenekit.core.scene.detach

@Composable
internal actual fun SceneSurface(scene: SceneKitScene, modifier: Modifier) {
    AndroidView(
        factory = { context -> TextureView(context).also { view -> scene.attach(view) } },
        modifier = modifier,
        onRelease = { view -> scene.detach(view) },
    )
}

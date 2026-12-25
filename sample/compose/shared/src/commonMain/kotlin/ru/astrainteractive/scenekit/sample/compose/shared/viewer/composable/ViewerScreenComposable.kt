package ru.astrainteractive.scenekit.sample.compose.shared.viewer.composable

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.CenterAlignedTopAppBar
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import ru.astrainteractive.scenekit.sample.compose.shared.resources.Res
import ru.astrainteractive.scenekit.sample.compose.shared.resources.ic_chevron_back
import ru.astrainteractive.scenekit.sample.compose.shared.resources.ic_tune
import ru.astrainteractive.scenekit.sample.compose.shared.resources.viewer_back_action
import ru.astrainteractive.scenekit.sample.compose.shared.resources.viewer_controls_action
import ru.astrainteractive.scenekit.sample.compose.shared.resources.viewer_load_error
import ru.astrainteractive.scenekit.sample.compose.shared.scene.composable.SceneStageComposable
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SceneState
import ru.astrainteractive.scenekit.sample.compose.shared.util.asComposableString
import ru.astrainteractive.scenekit.sample.compose.shared.util.asPainter
import ru.astrainteractive.scenekit.sample.compose.shared.util.toTitleResource

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun ViewerTopBarComposable(
    sampleScene: SampleScene,
    onBackClick: () -> Unit,
    onControlsClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    CenterAlignedTopAppBar(
        title = { Text(sampleScene.toTitleResource().asComposableString()) },
        modifier = modifier,
        navigationIcon = {
            FilledTonalIconButton(onClick = onBackClick) {
                Icon(
                    painter = Res.drawable.ic_chevron_back.asPainter(),
                    contentDescription = Res.string.viewer_back_action.asComposableString()
                )
            }
        },
        actions = {
            FilledTonalIconButton(onClick = onControlsClick) {
                Icon(
                    painter = Res.drawable.ic_tune.asPainter(),
                    contentDescription = Res.string.viewer_controls_action.asComposableString()
                )
            }
        },
        colors = TopAppBarDefaults.topAppBarColors(containerColor = Color.Transparent)
    )
}

@Composable
private fun SceneStatusComposable(
    isLoading: Boolean,
    isFailed: Boolean,
    modifier: Modifier = Modifier
) {
    Box(
        modifier = modifier,
        contentAlignment = Alignment.Center
    ) {
        AnimatedVisibility(
            visible = isLoading,
            enter = fadeIn(),
            exit = fadeOut()
        ) { CircularProgressIndicator() }
        AnimatedVisibility(
            visible = isFailed,
            enter = fadeIn(),
            exit = fadeOut()
        ) {
            Text(
                text = Res.string.viewer_load_error.asComposableString(),
                modifier = Modifier.padding(24.dp),
                style = MaterialTheme.typography.bodyLarge,
                textAlign = TextAlign.Center
            )
        }
    }
}

@Composable
internal fun ViewerScreenComposable(
    sampleScene: SampleScene,
    state: SceneState,
    onBackClick: () -> Unit,
    onControlsClick: () -> Unit,
    modifier: Modifier = Modifier,
    dialogContent: @Composable () -> Unit
) {
    Scaffold(
        modifier = modifier,
        topBar = {
            ViewerTopBarComposable(
                sampleScene = sampleScene,
                onBackClick = onBackClick,
                onControlsClick = onControlsClick
            )
        }
    ) { contentPadding ->
        Box(modifier = Modifier.fillMaxSize()) {
            SceneStageComposable(
                sampleScene = sampleScene,
                state = state,
                modifier = Modifier.fillMaxSize()
            )
            SceneStatusComposable(
                isLoading = state.isLoading,
                isFailed = state.isFailed,
                modifier = Modifier
                    .fillMaxSize()
                    .padding(contentPadding)
            )
        }
    }
    dialogContent.invoke()
}

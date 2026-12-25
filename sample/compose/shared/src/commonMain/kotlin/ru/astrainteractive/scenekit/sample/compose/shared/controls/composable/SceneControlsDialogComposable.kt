package ru.astrainteractive.scenekit.sample.compose.shared.controls.composable

import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.AlertDialogDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import ru.astrainteractive.scenekit.core.model.RenderSettings
import ru.astrainteractive.scenekit.sample.compose.shared.resources.Res
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_close_action
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_playing_label
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_restart_action
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_title
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SceneControls
import ru.astrainteractive.scenekit.sample.compose.shared.util.asComposableString

private const val MAX_HEIGHT_FRACTION = 0.6f

@Composable
private fun PlaybackRowComposable(
    isPlaying: Boolean,
    onPlayingChange: (Boolean) -> Unit,
    modifier: Modifier = Modifier
) {
    Row(
        modifier = modifier
            .fillMaxWidth()
            .toggleable(
                value = isPlaying,
                role = Role.Switch,
                onValueChange = onPlayingChange
            )
            .padding(vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Text(
            text = Res.string.controls_playing_label.asComposableString(),
            modifier = Modifier.weight(1f),
            style = MaterialTheme.typography.bodyLarge
        )
        Switch(checked = isPlaying, onCheckedChange = null)
    }
}

@Composable
private fun SceneControlsContentComposable(
    controls: SceneControls,
    onPlayingChange: (Boolean) -> Unit,
    onRenderSettingsChange: (RenderSettings) -> Unit,
    onRestartClick: () -> Unit,
    onCloseClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    Column(modifier = modifier.padding(24.dp)) {
        Text(text = Res.string.controls_title.asComposableString(), style = MaterialTheme.typography.headlineSmall)
        FadingScrollColumnComposable(
            contentSpacing = 12.dp,
            modifier = Modifier
                .weight(1f, fill = false)
                .padding(vertical = 16.dp)
        ) {
            item { PlaybackRowComposable(isPlaying = controls.isPlaying, onPlayingChange = onPlayingChange) }
            graphicsSettingsItems(
                renderSettings = controls.renderSettings,
                onRenderSettingsChange = onRenderSettingsChange
            )
        }
        Row(
            modifier = Modifier.align(Alignment.End),
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            TextButton(onClick = onRestartClick) { Text(Res.string.controls_restart_action.asComposableString()) }
            TextButton(onClick = onCloseClick) { Text(Res.string.controls_close_action.asComposableString()) }
        }
    }
}

@Composable
internal fun SceneControlsDialogComposable(
    controls: SceneControls,
    onPlayingChange: (Boolean) -> Unit,
    onRenderSettingsChange: (RenderSettings) -> Unit,
    onRestartClick: () -> Unit,
    onDismissRequest: () -> Unit,
    modifier: Modifier = Modifier
) {
    Dialog(
        onDismissRequest = onDismissRequest,
        properties = DialogProperties(usePlatformDefaultWidth = false)
    ) {
        BoxWithConstraints(
            modifier = modifier.fillMaxSize(),
            contentAlignment = Alignment.BottomCenter
        ) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .pointerInput(onDismissRequest) { detectTapGestures { _ -> onDismissRequest.invoke() } }
            )
            Surface(
                modifier = Modifier
                    .safeDrawingPadding()
                    .padding(16.dp)
                    .widthIn(max = 560.dp)
                    .fillMaxWidth()
                    .heightIn(max = this@BoxWithConstraints.maxHeight * MAX_HEIGHT_FRACTION),
                shape = AlertDialogDefaults.shape,
                color = AlertDialogDefaults.containerColor,
                tonalElevation = AlertDialogDefaults.TonalElevation
            ) {
                SceneControlsContentComposable(
                    controls = controls,
                    onPlayingChange = onPlayingChange,
                    onRenderSettingsChange = onRenderSettingsChange,
                    onRestartClick = onRestartClick,
                    onCloseClick = onDismissRequest
                )
            }
        }
    }
}

package ru.astrainteractive.scenekit.sample.compose.shared.controls.composable

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.RadioButton
import androidx.compose.material3.SheetValue
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.rememberBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import ru.astrainteractive.scenekit.sample.compose.shared.controls.util.toLabelResource
import ru.astrainteractive.scenekit.sample.compose.shared.resources.Res
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_playing_label
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_quality_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_restart_action
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_title
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SceneControls
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SceneQuality
import ru.astrainteractive.scenekit.sample.compose.shared.util.asComposableString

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
private fun QualityRowComposable(
    quality: SceneQuality,
    isSelected: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    Row(
        modifier = modifier
            .fillMaxWidth()
            .selectable(
                selected = isSelected,
                role = Role.RadioButton,
                onClick = onClick
            )
            .padding(vertical = 12.dp),
        horizontalArrangement = Arrangement.spacedBy(16.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        RadioButton(selected = isSelected, onClick = null)
        Text(text = quality.toLabelResource().asComposableString(), style = MaterialTheme.typography.bodyLarge)
    }
}

@Composable
private fun QualityChoiceComposable(
    selectedQuality: SceneQuality,
    onQualitySelect: (SceneQuality) -> Unit,
    modifier: Modifier = Modifier
) {
    Column(modifier = modifier) {
        Text(
            text = Res.string.controls_quality_title.asComposableString(),
            style = MaterialTheme.typography.titleMedium
        )
        Column(modifier = Modifier.selectableGroup()) {
            SceneQuality.entries.forEach { quality ->
                QualityRowComposable(
                    quality = quality,
                    isSelected = quality == selectedQuality,
                    onClick = { onQualitySelect.invoke(quality) }
                )
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun SceneControlsSheetComposable(
    controls: SceneControls,
    onPlayingChange: (Boolean) -> Unit,
    onQualitySelect: (SceneQuality) -> Unit,
    onRestartClick: () -> Unit,
    onDismissRequest: () -> Unit,
    modifier: Modifier = Modifier
) {
    ModalBottomSheet(
        onDismissRequest = onDismissRequest,
        modifier = modifier,
        sheetState = rememberBottomSheetState(
            initialValue = SheetValue.Hidden,
            enabledValues = setOf(SheetValue.Hidden, SheetValue.Expanded)
        )
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 24.dp)
                .padding(bottom = 24.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            Text(text = Res.string.controls_title.asComposableString(), style = MaterialTheme.typography.titleLarge)
            PlaybackRowComposable(isPlaying = controls.isPlaying, onPlayingChange = onPlayingChange)
            QualityChoiceComposable(selectedQuality = controls.quality, onQualitySelect = onQualitySelect)
            OutlinedButton(
                onClick = onRestartClick,
                modifier = Modifier.fillMaxWidth()
            ) { Text(Res.string.controls_restart_action.asComposableString()) }
        }
    }
}

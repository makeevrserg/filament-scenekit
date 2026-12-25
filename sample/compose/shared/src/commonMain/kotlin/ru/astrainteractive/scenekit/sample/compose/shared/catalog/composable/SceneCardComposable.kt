package ru.astrainteractive.scenekit.sample.compose.shared.catalog.composable

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Card
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene
import ru.astrainteractive.scenekit.sample.compose.shared.util.asComposableString
import ru.astrainteractive.scenekit.sample.compose.shared.util.toDescriptionResource
import ru.astrainteractive.scenekit.sample.compose.shared.util.toTitleResource

@Composable
internal fun SceneCardComposable(
    scene: SampleScene,
    isEnabled: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    Card(
        onClick = onClick,
        modifier = modifier.fillMaxWidth(),
        enabled = isEnabled
    ) {
        Column(
            modifier = Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(4.dp)
        ) {
            Text(text = scene.toTitleResource().asComposableString(), style = MaterialTheme.typography.titleMedium)
            Text(text = scene.toDescriptionResource().asComposableString(), style = MaterialTheme.typography.bodyMedium)
        }
    }
}

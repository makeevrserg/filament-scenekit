package ru.astrainteractive.scenekit.sample.compose.shared.catalog.composable

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.plus
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.CenterAlignedTopAppBar
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import ru.astrainteractive.scenekit.sample.compose.shared.catalog.model.CatalogState
import ru.astrainteractive.scenekit.sample.compose.shared.resources.Res
import ru.astrainteractive.scenekit.sample.compose.shared.resources.catalog_import_error
import ru.astrainteractive.scenekit.sample.compose.shared.resources.catalog_title
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene
import ru.astrainteractive.scenekit.sample.compose.shared.util.asComposableString

@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun CatalogScreenComposable(
    state: CatalogState,
    scenes: List<SampleScene>,
    onSceneClick: (SampleScene) -> Unit,
    modifier: Modifier = Modifier
) {
    Scaffold(
        modifier = modifier,
        topBar = { CenterAlignedTopAppBar(title = { Text(Res.string.catalog_title.asComposableString()) }) }
    ) { contentPadding ->
        LazyColumn(
            modifier = Modifier.fillMaxSize(),
            contentPadding = contentPadding + PaddingValues(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            items(
                items = scenes,
                key = SampleScene::name
            ) { scene ->
                SceneCardComposable(
                    scene = scene,
                    isEnabled = !state.isImporting,
                    onClick = { onSceneClick.invoke(scene) }
                )
            }
            item {
                AnimatedVisibility(visible = state.isImportFailed) {
                    Text(
                        text = Res.string.catalog_import_error.asComposableString(),
                        color = MaterialTheme.colorScheme.error,
                        style = MaterialTheme.typography.bodyMedium
                    )
                }
            }
        }
    }
}

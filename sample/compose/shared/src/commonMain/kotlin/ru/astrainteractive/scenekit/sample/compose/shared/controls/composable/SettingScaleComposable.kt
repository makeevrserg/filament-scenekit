package ru.astrainteractive.scenekit.sample.compose.shared.controls.composable

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import kotlin.math.roundToInt

private const val PERCENT = 100
private const val PERCENT_STEP = 5

@Composable
internal fun SettingScaleComposable(
    title: String,
    value: Float,
    minPercent: Int,
    onValueChange: (Float) -> Unit,
    modifier: Modifier = Modifier
) {
    val percent = value.times(PERCENT).roundToInt()
    Column(modifier = modifier.fillMaxWidth()) {
        Row {
            Text(
                text = title,
                modifier = Modifier.weight(1f),
                style = MaterialTheme.typography.bodyLarge
            )
            Text(text = "$percent%", style = MaterialTheme.typography.bodyLarge)
        }
        Slider(
            value = percent.toFloat(),
            onValueChange = { next -> onValueChange.invoke(next.roundToInt() / PERCENT.toFloat()) },
            modifier = Modifier.semantics { contentDescription = title },
            valueRange = minPercent.toFloat()..PERCENT.toFloat(),
            steps = (PERCENT - minPercent) / PERCENT_STEP - 1
        )
    }
}

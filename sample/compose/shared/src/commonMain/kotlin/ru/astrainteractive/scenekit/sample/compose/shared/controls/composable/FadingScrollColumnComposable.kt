package ru.astrainteractive.scenekit.sample.compose.shared.controls.composable

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.gestures.animateScrollBy
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.Icon
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.painter.Painter
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import ru.astrainteractive.scenekit.sample.compose.shared.resources.Res
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_scroll_down_action
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_scroll_up_action
import ru.astrainteractive.scenekit.sample.compose.shared.resources.ic_chevron_down
import ru.astrainteractive.scenekit.sample.compose.shared.resources.ic_chevron_up
import ru.astrainteractive.scenekit.sample.compose.shared.util.asComposableString
import ru.astrainteractive.scenekit.sample.compose.shared.util.asPainter

private fun LazyListState.measureTopOverflow(): Int {
    return if (firstVisibleItemIndex > 0) Int.MAX_VALUE else firstVisibleItemScrollOffset
}

private fun LazyListState.measureBottomOverflow(): Int {
    val lastItem = layoutInfo.visibleItemsInfo.lastOrNull() ?: return 0
    val isLastVisible = lastItem.index == layoutInfo.totalItemsCount - 1
    return if (isLastVisible) lastItem.offset + lastItem.size - layoutInfo.viewportEndOffset else Int.MAX_VALUE
}

private fun DrawScope.drawEdgeFades(listState: LazyListState) {
    val maxFade = 40.dp.toPx()
    val topFade = listState.measureTopOverflow().toFloat().coerceAtMost(maxFade)
    val bottomFade = listState.measureBottomOverflow().toFloat().coerceAtMost(maxFade)
    if (topFade > 0f) {
        drawRect(
            brush = Brush.verticalGradient(
                colors = listOf(Color.Transparent, Color.Black),
                startY = 0f,
                endY = topFade
            ),
            size = Size(size.width, topFade),
            blendMode = BlendMode.DstIn
        )
    }
    if (bottomFade > 0f) {
        drawRect(
            brush = Brush.verticalGradient(
                colors = listOf(Color.Black, Color.Transparent),
                startY = size.height - bottomFade,
                endY = size.height
            ),
            topLeft = Offset(0f, size.height - bottomFade),
            size = Size(size.width, bottomFade),
            blendMode = BlendMode.DstIn
        )
    }
}

@Composable
private fun ScrollButtonComposable(
    isVisible: Boolean,
    painter: Painter,
    contentDescription: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    AnimatedVisibility(
        visible = isVisible,
        modifier = modifier,
        enter = fadeIn(),
        exit = fadeOut()
    ) {
        FilledTonalIconButton(
            onClick = onClick,
            modifier = Modifier.size(36.dp)
        ) { Icon(painter = painter, contentDescription = contentDescription) }
    }
}

@Composable
internal fun FadingScrollColumnComposable(
    contentSpacing: Dp,
    modifier: Modifier = Modifier,
    content: LazyListScope.() -> Unit
) {
    val listState = rememberLazyListState()
    val coroutineScope = rememberCoroutineScope()
    Box(modifier = modifier) {
        LazyColumn(
            modifier = Modifier
                .graphicsLayer { compositingStrategy = CompositingStrategy.Offscreen }
                .drawWithContent {
                    drawContent()
                    drawEdgeFades(listState)
                },
            state = listState,
            verticalArrangement = Arrangement.spacedBy(contentSpacing),
            content = content
        )
        ScrollButtonComposable(
            isVisible = listState.canScrollBackward,
            painter = Res.drawable.ic_chevron_up.asPainter(),
            contentDescription = Res.string.controls_scroll_up_action.asComposableString(),
            onClick = { coroutineScope.launch { listState.animateScrollToItem(0) } },
            modifier = Modifier
                .align(Alignment.TopCenter)
                .offset(y = (-18).dp)
        )
        ScrollButtonComposable(
            isVisible = listState.canScrollForward,
            painter = Res.drawable.ic_chevron_down.asPainter(),
            contentDescription = Res.string.controls_scroll_down_action.asComposableString(),
            onClick = {
                coroutineScope.launch {
                    listState.animateScrollToItem(listState.layoutInfo.totalItemsCount - 1)
                    listState.animateScrollBy(listState.measureBottomOverflow().toFloat())
                }
            },
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .offset(y = 18.dp)
        )
    }
}

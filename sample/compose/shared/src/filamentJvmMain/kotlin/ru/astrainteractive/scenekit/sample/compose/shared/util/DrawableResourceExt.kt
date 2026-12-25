package ru.astrainteractive.scenekit.sample.compose.shared.util

import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.painter.Painter
import org.jetbrains.compose.resources.DrawableResource
import org.jetbrains.compose.resources.painterResource

@Composable
internal fun DrawableResource.asPainter(): Painter = painterResource(this)

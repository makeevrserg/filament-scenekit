package ru.astrainteractive.scenekit.sample.compose.shared.util

import androidx.compose.runtime.Composable
import org.jetbrains.compose.resources.StringResource
import org.jetbrains.compose.resources.stringResource

@Composable
internal fun StringResource.asComposableString(): String = stringResource(this)

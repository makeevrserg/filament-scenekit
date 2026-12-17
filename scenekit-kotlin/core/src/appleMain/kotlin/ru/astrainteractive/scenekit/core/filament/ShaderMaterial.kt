package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFMaterial
import kotlinx.cinterop.CPointer

internal class ShaderMaterial(val file: String, val material: CPointer<SKFMaterial>)

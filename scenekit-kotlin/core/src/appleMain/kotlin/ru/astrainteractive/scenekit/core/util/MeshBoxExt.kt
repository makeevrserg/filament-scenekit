package ru.astrainteractive.scenekit.core.util

import kotlinx.cinterop.CValue
import kotlinx.cinterop.cValue
import ru.astrainteractive.scenekit.core.geometry.model.MeshBox
import ru.astrainteractive.scenekit.filamentapple.SKFBox

internal fun MeshBox.toCValue(): CValue<SKFBox> {
    val box = this
    return cValue {
        cx = box.cx
        cy = box.cy
        cz = box.cz
        hx = box.hx
        hy = box.hy
        hz = box.hz
    }
}

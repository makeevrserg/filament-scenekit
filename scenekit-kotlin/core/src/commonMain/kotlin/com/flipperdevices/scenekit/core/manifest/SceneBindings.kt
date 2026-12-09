package com.flipperdevices.scenekit.core.manifest

import com.flipperdevices.scenekit.core.model.BindingSpec
import com.flipperdevices.scenekit.core.util.asArray
import com.flipperdevices.scenekit.core.util.asBoolean
import com.flipperdevices.scenekit.core.util.asDouble
import com.flipperdevices.scenekit.core.util.asObject
import com.flipperdevices.scenekit.core.util.asText
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject

private const val DEFAULT_MAX = 1.0

private fun numberSpec(name: String, spec: JsonObject, default: JsonObject?): BindingSpec.Number {
    val value = default?.get("value").asDouble() ?: 0.0
    val min = spec["min"].asDouble() ?: 0.0
    val max = spec["max"].asDouble() ?: if (value > DEFAULT_MAX) value * 2 else DEFAULT_MAX
    return BindingSpec.Number(
        name = name,
        default = value,
        min = min,
        max = if (max > min) max else min + DEFAULT_MAX,
    )
}

internal fun parseBindings(array: JsonArray): List<BindingSpec> = array.mapNotNull { element ->
    val spec = element.asObject() ?: return@mapNotNull null
    val name = spec["id"].asText().orEmpty()
    val default = spec["default"].asObject()
    when (spec["kind"].asText()) {
        "number" -> numberSpec(name, spec, default)
        "bool" -> BindingSpec.Bool(name, default?.get("value").asBoolean() ?: false)
        "trigger" -> BindingSpec.Trigger(name)
        "enum" -> BindingSpec.Choice(
            name = name,
            default = default?.get("value").asText().orEmpty(),
            options = spec["options"].asArray().mapNotNull { option -> option.asText() },
        )
        else -> null
    }
}

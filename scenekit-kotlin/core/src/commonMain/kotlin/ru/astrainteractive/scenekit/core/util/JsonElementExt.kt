package ru.astrainteractive.scenekit.core.util

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.doubleOrNull

internal fun JsonElement?.asObject(): JsonObject? = this as? JsonObject

internal fun JsonElement?.asArray(): JsonArray = this as? JsonArray ?: JsonArray(emptyList())

internal fun JsonElement?.asText(): String? {
    return (this as? JsonPrimitive)
        ?.takeIf(JsonPrimitive::isString)
        ?.content
}

internal fun JsonElement?.asDouble(): Double? {
    return (this as? JsonPrimitive)
        ?.takeIf { primitive -> !primitive.isString }
        ?.doubleOrNull
}

internal fun JsonElement?.asBoolean(): Boolean? {
    return (this as? JsonPrimitive)
        ?.takeIf { primitive -> !primitive.isString }
        ?.booleanOrNull
}

internal fun JsonElement?.toFloatArray(): FloatArray? {
    return (this as? JsonArray)
        ?.mapNotNull { element -> element.asDouble()?.toFloat() }
        ?.toFloatArray()
}

package com.flipperdevices.scenekit.core.util

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.doubleOrNull

internal fun JsonElement?.asObject(): JsonObject? = this as? JsonObject

internal fun JsonElement?.asArray(): JsonArray = this as? JsonArray ?: JsonArray(emptyList())

internal fun JsonElement?.asText(): String? = (this as? JsonPrimitive)?.takeIf { it.isString }?.content

internal fun JsonElement?.asDouble(): Double? = (this as? JsonPrimitive)?.takeIf { !it.isString }?.doubleOrNull

internal fun JsonElement?.asBoolean(): Boolean? = (this as? JsonPrimitive)?.takeIf { !it.isString }?.booleanOrNull

internal fun JsonElement?.asFloats(): FloatArray? = (this as? JsonArray)?.mapNotNull { it.asDouble()?.toFloat() }?.toFloatArray()

internal fun JsonObject.float(key: String, default: Float): Float = this[key].asDouble()?.toFloat() ?: default

internal fun JsonObject.bool(key: String, default: Boolean): Boolean = this[key].asBoolean() ?: default

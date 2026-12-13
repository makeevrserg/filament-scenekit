package ru.astrainteractive.scenekit.core.util

import kotlinx.serialization.SerializationException
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import ru.astrainteractive.scenekit.core.material.model.MaterialId
import ru.astrainteractive.scenekit.core.material.model.MaterialParams
import ru.astrainteractive.scenekit.core.material.model.SamplerSpec
import ru.astrainteractive.scenekit.core.material.model.UniformSpec
import ru.astrainteractive.scenekit.core.model.SceneParseError

private const val MATERIAL_SOURCE_EXTENSION = ".mat"

private fun buildUniforms(root: JsonObject): List<UniformSpec> {
    return root["uniforms"]
        .asArray()
        .mapNotNull(JsonElement::asObject)
        .map { uniform ->
            val raw = uniform["default"]
            UniformSpec(
                name = uniform["name"].asText().orEmpty(),
                type = uniform["type"].asText().orEmpty(),
                default = raw.toFloatArray() ?: floatArrayOf(raw.asDouble()?.toFloat() ?: 0f),
            )
        }
}

private fun buildSamplers(root: JsonObject): List<SamplerSpec> {
    return root["samplers"]
        .asArray()
        .mapNotNull(JsonElement::asObject)
        .map { sampler ->
            SamplerSpec(
                name = sampler["name"].asText().orEmpty(),
                type = sampler["type"].asText().orEmpty(),
                srgb = sampler["srgb"].asBoolean() ?: false,
                width = sampler["width"].asDouble()?.toInt() ?: 1,
                height = sampler["height"].asDouble()?.toInt() ?: 1,
                textures = sampler["textures"].asArray().mapNotNull { entry -> entry.asDouble()?.toInt() },
            )
        }
}

internal fun parseMaterialParams(id: String, rawJson: String): Result<MaterialParams> {
    val root = runCatching { Json.parseToJsonElement(rawJson) }
        .fold(
            onSuccess = JsonElement::asObject,
            onFailure = { t ->
                val message = when (t) {
                    is SerializationException -> "Invalid material params JSON for $id"
                    is IllegalArgumentException -> "Malformed material params payload for $id"
                    else -> "Could not parse material params for $id"
                }
                return Result.failure(SceneParseError(message, t))
            },
        )
        ?: return Result.failure(SceneParseError("Material params root is not an object for $id", null))

    val paths = buildMap {
        root["paths"].asObject().orEmpty().forEach { (key, value) ->
            val uniformName = value.asObject()?.get("uniform").asText()
            if (uniformName != null) put(key, uniformName)
        }
    }
    val variants = root["variants"].asArray().mapNotNull(JsonElement::asObject)
    val shaders = buildMap {
        variants.forEach { variant ->
            val kind = variant["kind"].asText()
            val file = variant["file"].asText()
            if (kind != null && file != null) put(kind, file.removeSuffix(MATERIAL_SOURCE_EXTENSION))
        }
    }
    val shaderKeys = buildMap {
        variants.forEach { variant ->
            val file = variant["file"].asText()
            val key = variant["key"].asText()
            if (file != null && key != null) put(file.removeSuffix(MATERIAL_SOURCE_EXTENSION), key)
        }
    }
    return Result.success(
        MaterialParams(
            id = MaterialId(id),
            uniforms = buildUniforms(root),
            samplers = buildSamplers(root),
            paths = paths,
            blending = root["blending"].asText().orEmpty(),
            shaders = shaders,
            shaderKeys = shaderKeys,
        ),
    )
}

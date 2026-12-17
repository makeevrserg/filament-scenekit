package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFMaterialInstance
import kotlinx.cinterop.CPointer
import kotlinx.serialization.SerializationException
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import ru.astrainteractive.scenekit.core.util.asArray
import ru.astrainteractive.scenekit.core.util.asBoolean
import ru.astrainteractive.scenekit.core.util.asDouble
import ru.astrainteractive.scenekit.core.util.asObject
import ru.astrainteractive.scenekit.core.util.asText
import ru.astrainteractive.scenekit.core.util.toFloatArray

internal class UniformSpec(
    val name: String,
    val type: String,
    val initial: FloatArray,
)

internal data class SamplerSpec(
    val name: String,
    val type: String,
    val srgb: Boolean,
    val width: Int,
    val height: Int,
    val textures: List<Int>,
)

internal class MaterialParams(
    val uniforms: List<UniformSpec>,
    val samplers: List<SamplerSpec>,
    val paths: Map<String, String>,
    val blending: String,
    val shaders: Map<String, String>,
    val shaderKeys: Map<String, String>,
)

internal class MaterialState(val params: MaterialParams) {
    val specs: Map<String, UniformSpec> = params.uniforms.associateBy(UniformSpec::name)
    val values: MutableMap<String, FloatArray> = params.uniforms.associateTo(HashMap()) { spec -> spec.name to spec.initial }
    val uniforms: MutableMap<String, MaterialUniform> = HashMap()
    val instances: MutableList<CPointer<SKFMaterialInstance>> = ArrayList()
}

internal class MaterialUniform(
    val state: MaterialState,
    val spec: UniformSpec,
)

private const val MATERIAL_SOURCE_EXTENSION = ".mat"

internal fun parseMaterialParams(rawJson: String): MaterialParams? {
    val root = try {
        Json.parseToJsonElement(rawJson).asObject()
    } catch (_: SerializationException) {
        null
    } ?: return null
    val paths = buildMap {
        root["paths"].asObject().orEmpty().forEach { (key, value) ->
            value.asObject()?.get("uniform").asText()?.let { uniform -> put(key, uniform) }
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
    return MaterialParams(
        uniforms = buildUniforms(root),
        samplers = buildSamplers(root),
        paths = paths,
        blending = root["blending"].asText().orEmpty(),
        shaders = shaders,
        shaderKeys = shaderKeys,
    )
}

private fun buildUniforms(root: JsonObject): List<UniformSpec> {
    return root["uniforms"]
        .asArray()
        .mapNotNull(JsonElement::asObject)
        .map { uniform ->
            val raw = uniform["default"]
            UniformSpec(
                name = uniform["name"].asText().orEmpty(),
                type = uniform["type"].asText().orEmpty(),
                initial = raw.toFloatArray() ?: floatArrayOf(raw.asDouble()?.toFloat() ?: 0f),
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

package com.flipperdevices.scenekit.core.manifest

import com.flipperdevices.scenekit.core.model.BindingSpec
import com.flipperdevices.scenekit.core.util.asArray
import com.flipperdevices.scenekit.core.util.asBoolean
import com.flipperdevices.scenekit.core.util.asDouble
import com.flipperdevices.scenekit.core.util.asFloats
import com.flipperdevices.scenekit.core.util.asObject
import com.flipperdevices.scenekit.core.util.asText
import com.flipperdevices.scenekit.core.util.float
import kotlin.math.PI
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject

internal class ManifestNode(
    val uid: String,
    val kind: String,
    val name: String,
    val children: List<Int>,
    val datablock: String?,
    val light: String?,
    val camera: String?,
)

internal class ManifestLight(
    val id: String,
    val type: String,
    val color: FloatArray,
    val intensity: Float,
    val range: Float,
    val innerCone: Float,
    val outerCone: Float,
    val castShadows: Boolean?,
)

internal class ManifestCamera(val id: String, val yfov: Float, val near: Float, val far: Float, val aperture: Float)

internal class ManifestPrimitive(val material: String?, val attributes: List<JsonObject>, val indices: JsonObject?)

internal class ManifestDatablock(val uid: String, val name: String, val procedural: JsonObject?, val primitives: List<ManifestPrimitive>)

internal class SceneManifest(text: String) {
    val root: JsonObject = Json.parseToJsonElement(text).jsonObject
    val nodes: List<ManifestNode> = root["nodes"].asArray().mapNotNull { it.asObject()?.let(::node) }
    val lights: Map<String, ManifestLight> = root["lights"].asArray().mapNotNull { it.asObject()?.let(::light) }.associateBy { it.id }
    val cameras: Map<String, ManifestCamera> = root["cameras"].asArray().mapNotNull { it.asObject()?.let(::camera) }.associateBy { it.id }
    val datablocks: Map<String, ManifestDatablock> = root["datablocks"].asArray().mapNotNull { it.asObject()?.let(::datablock) }.associateBy { it.uid }
    val activeCamera: String? = root["activeCamera"].asText()
    val renderSettings: JsonObject = root["renderSettings"].asObject() ?: JsonObject(emptyMap())
    val environments: List<JsonObject> = root["scene"].asObject()?.get("environments").asArray().mapNotNull { it.asObject() }
    val bindings: List<BindingSpec> = parseBindings(root["bindings"].asArray())
    val clonerSources: Set<String> = root["generators"].asArray()
        .mapNotNull { it.asObject()?.get("cloner").asObject() }
        .flatMap { cloner -> cloner["sources"].asArray().mapNotNull { it.asText() } }
        .toSet()
    private val textures = root["textures"].asArray().mapNotNull { it.asObject() }
    private val images = root["images"].asArray().mapNotNull { it.asObject() }

    fun imageUri(textureIndex: Int): String? {
        val source = textures.getOrNull(textureIndex)?.get("source").asDouble()?.toInt() ?: return null
        return images.getOrNull(source)?.get("uri").asText()
    }

    private fun node(o: JsonObject) = ManifestNode(
        uid = o["uid"].asText().orEmpty(),
        kind = o["kind"].asText().orEmpty(),
        name = o["name"].asText().orEmpty(),
        children = o["children"].asArray().mapNotNull { it.asDouble()?.toInt() },
        datablock = o["datablock"].asText(),
        light = o["light"].asText(),
        camera = o["camera"].asText(),
    )

    private fun light(o: JsonObject) = ManifestLight(
        id = o["id"].asText().orEmpty(),
        type = o["lightType"].asText() ?: "point",
        color = o["color"].asFloats()?.takeIf { it.size >= 3 } ?: floatArrayOf(1f, 1f, 1f),
        intensity = o.float("intensity", 0f),
        range = o.float("range", 0f),
        innerCone = o.float("innerConeAngle", 0f),
        outerCone = o.float("outerConeAngle", (PI / 4).toFloat()),
        castShadows = o["castShadows"].asBoolean(),
    )

    private fun camera(o: JsonObject) = ManifestCamera(
        id = o["id"].asText().orEmpty(),
        yfov = o.float("yfov", (PI / 3).toFloat()),
        near = o.float("znear", 0.1f),
        far = o.float("zfar", 1000f),
        aperture = o.float("aperture", 16f),
    )

    private fun datablock(o: JsonObject) = ManifestDatablock(
        uid = o["uid"].asText().orEmpty(),
        name = o["name"].asText().orEmpty(),
        procedural = o["procedural"].asObject(),
        primitives = o["primitives"].asArray().mapNotNull { it.asObject() }.map { p ->
            ManifestPrimitive(
                material = p["material"].asText(),
                attributes = p["attributes"].asArray().mapNotNull { it.asObject() },
                indices = p["indices"].asObject(),
            )
        },
    )
}

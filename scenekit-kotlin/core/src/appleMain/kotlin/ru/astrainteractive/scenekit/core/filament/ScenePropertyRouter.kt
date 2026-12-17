package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFEngine
import kotlinx.cinterop.CPointer
import ru.astrainteractive.scenekit.filamentapple.skf_light_set_intensity
import ru.astrainteractive.scenekit.filamentapple.skf_light_set_intensity_candela
import ru.astrainteractive.scenekit.filamentapple.skf_light_set_spot_cone
import sceneapi.v1.CameraDesc
import sceneapi.v1.LightType
import sceneapi.v1.Property
import kotlin.math.PI

internal class ScenePropertyRouter(
    private val engine: CPointer<SKFEngine>,
    private val stage: SceneStage,
    private val look: SceneLook,
    private val materials: MaterialLibrary,
    private val activeCamera: CameraDesc?,
) {
    private var routes: List<PropertyRoute> = emptyList()
    private val lightTargets = HashMap<String, LightTarget>()

    fun buildRoutes(pointers: List<String>, lightNodes: List<LightNode>) {
        routes = pointers.map { pointer -> buildRoute(pointer, lightNodes) }
    }

    fun apply(properties: List<Property>) {
        properties.forEach { property ->
            when (val route = routes.getOrNull(property.index) ?: PropertyRoute.Ignored) {
                PropertyRoute.Ignored -> Unit
                PropertyRoute.Saturation -> findFirstComponent(property)?.let(look::updateSaturation)
                PropertyRoute.CameraFov -> {
                    val lens = activeCamera
                    val value = findFirstComponent(property)
                    if (lens != null && value != null) stage.setLens(value, lens.near, lens.far)
                }

                is PropertyRoute.Light -> {
                    findFirstComponent(property)?.let { value -> route.target.update(route.field, value) }
                }

                is PropertyRoute.MaterialOverride -> applyMaterialOverride(route.uniform, property)
            }
        }
        lightTargets.values.forEach(::applyLightUpdate)
    }

    fun applyIntensity(entity: UInt, type: LightType, value: Float) {
        when (type) {
            LightType.LIGHT_TYPE_DIRECTIONAL -> skf_light_set_intensity(engine, entity, value)
            LightType.LIGHT_TYPE_SPOT -> {
                skf_light_set_intensity_candela(engine, entity, value / (SPHERE_FACTOR * PI.toFloat()))
            }

            else -> skf_light_set_intensity_candela(engine, entity, value)
        }
    }

    private fun buildRoute(pointer: String, lightNodes: List<LightNode>): PropertyRoute {
        val parts = pointer.split('/')
        val kind = parts.firstOrNull() ?: return PropertyRoute.Ignored
        if (kind == RENDER_SETTINGS) {
            val isSaturation = parts.drop(1).joinToString("/") == SATURATION_PATH
            return if (isSaturation) PropertyRoute.Saturation else PropertyRoute.Ignored
        }
        if (parts.size < 2) return PropertyRoute.Ignored
        val id = parts[1]
        val path = parts.drop(PROPERTY_PATH_PREFIX_COUNT).joinToString("/")
        return when (kind) {
            "materialOverrides" -> {
                materials.findUniform(id, path)?.let(PropertyRoute::MaterialOverride) ?: PropertyRoute.Ignored
            }

            "lights" -> buildLightRoute(id, path, lightNodes)
            "cameras" -> if (path == "yfov" && id == activeCamera?.id) PropertyRoute.CameraFov else PropertyRoute.Ignored
            else -> PropertyRoute.Ignored
        }
    }

    private fun buildLightRoute(id: String, path: String, lightNodes: List<LightNode>): PropertyRoute {
        val field = when (path) {
            "intensity" -> LightField.INTENSITY
            "innerConeAngle" -> LightField.INNER_CONE
            "outerConeAngle" -> LightField.OUTER_CONE
            else -> return PropertyRoute.Ignored
        }
        val target = lightTargets.getOrPut(id) { LightTarget(lightNodes.filter { node -> node.light.id == id }) }
        return PropertyRoute.Light(target, field)
    }

    private fun findFirstComponent(property: Property): Float? {
        property.number?.let { number -> return number.toFloat() }
        property.flag?.let { flag -> return if (flag) 1f else 0f }
        return property.vector?.components?.firstOrNull()?.toFloat()
    }

    private fun applyMaterialOverride(uniform: MaterialUniform, property: Property) {
        val number = property.number
        val flag = property.flag
        val components = property.vector?.components.orEmpty()
        when {
            number != null -> materials.updateUniform(uniform, floatArrayOf(number.toFloat()))
            flag != null -> materials.updateUniform(uniform, floatArrayOf(if (flag) 1f else 0f))
            components.isNotEmpty() -> {
                val values = FloatArray(components.size) { index -> components[index].toFloat() }
                materials.updateUniform(uniform, values)
            }
        }
    }

    private fun applyLightUpdate(target: LightTarget) {
        val hasCone = target.inner != null || target.outer != null
        if (target.intensity == null && !hasCone) return
        target.nodes.forEach { node ->
            val intensity = target.intensity
            if (intensity != null && intensity != node.intensity) {
                node.intensity = intensity
                applyIntensity(node.entity, node.light.light_type, intensity)
            }
            val inner = target.inner ?: node.innerCone
            val outer = target.outer ?: node.outerCone
            if (hasCone && (inner != node.innerCone || outer != node.outerCone)) {
                node.innerCone = inner
                node.outerCone = outer
                skf_light_set_spot_cone(engine, node.entity, inner, outer)
            }
        }
        target.intensity = null
        target.inner = null
        target.outer = null
    }

    private companion object {
        const val RENDER_SETTINGS = "render_settings"
        const val SATURATION_PATH = "tone_mapping/saturation"
        const val PROPERTY_PATH_PREFIX_COUNT = 2
        const val SPHERE_FACTOR = 4f
    }
}

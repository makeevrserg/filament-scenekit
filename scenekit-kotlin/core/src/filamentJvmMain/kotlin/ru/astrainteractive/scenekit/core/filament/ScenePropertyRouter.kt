package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine
import com.google.android.filament.LightManager
import ru.astrainteractive.scenekit.core.manifest.model.RenderOptions
import ru.astrainteractive.scenekit.core.manifest.util.resolveLightScale
import sceneapi.v1.CameraDesc
import sceneapi.v1.Property

internal class ScenePropertyRouter(
    private val engine: Engine,
    private val stage: SceneStage,
    private val look: SceneLook,
    private val materials: MaterialLibrary,
    private val activeCamera: CameraDesc?,
    private val options: RenderOptions,
) {
    private val lightTargets = HashMap<String, LightTarget>()
    private val scalarValue = FloatArray(1)
    private var routes = emptyArray<PropertyRoute>()
    private var lightUpdates = emptyList<LightTarget>()

    private fun findFirstComponent(property: Property): Float? {
        val number = property.number
            ?: property.flag?.let { isSet -> if (isSet) 1.0 else 0.0 }
            ?: property.vector?.components?.firstOrNull()
        return number?.toFloat()
    }

    private fun buildRoute(pointer: String, lightNodes: List<LightNode>): PropertyRoute {
        val parts = pointer.trim('/').split('/')
        val kind = parts.first()
        if (kind == "render_settings") {
            val isSaturation = parts.drop(1).joinToString("/") == "tone_mapping/saturation"
            return if (isSaturation) PropertyRoute.Saturation else PropertyRoute.Ignored
        }
        val id = parts.getOrNull(1) ?: return PropertyRoute.Ignored
        val path = parts.drop(2).joinToString("/")
        return when (kind) {
            "materialOverrides" -> {
                materials.findUniform(id, path)?.let(PropertyRoute::MaterialOverride) ?: PropertyRoute.Ignored
            }
            "lights" -> {
                val field = when (path) {
                    "intensity" -> LightField.INTENSITY
                    "innerConeAngle" -> LightField.INNER_CONE
                    "outerConeAngle" -> LightField.OUTER_CONE
                    else -> return PropertyRoute.Ignored
                }
                val target = lightTargets.getOrPut(id) {
                    LightTarget(
                        nodes = lightNodes.filter { node -> node.light.id == id },
                        scale = options.resolveLightScale(id),
                    )
                }
                PropertyRoute.Light(target, field)
            }
            "cameras" -> {
                val isActiveFov = path == "yfov" && id == activeCamera?.id
                if (isActiveFov) PropertyRoute.CameraFov else PropertyRoute.Ignored
            }
            else -> PropertyRoute.Ignored
        }
    }

    private fun applyMaterialOverride(route: PropertyRoute.MaterialOverride, property: Property) {
        val scalar = property.number ?: property.flag?.let { isSet -> if (isSet) 1.0 else 0.0 }
        if (scalar != null) {
            scalarValue[0] = scalar.toFloat()
            materials.setUniform(route.uniform, scalarValue)
            return
        }
        val components = property.vector?.components?.takeIf(List<Double>::isNotEmpty) ?: return
        materials.setUniform(route.uniform, FloatArray(components.size) { index -> components[index].toFloat() })
    }

    private fun applyLightUpdate(target: LightTarget) {
        val hasUpdate = target.intensity != null || target.inner != null || target.outer != null
        if (!hasUpdate) return
        val lights = engine.lightManager
        target.nodes.forEach { node ->
            val instance = lights.getInstance(node.entity)
            val intensity = target.intensity
            if (intensity != null) {
                val scaled = intensity * target.scale
                if (scaled != node.intensity) {
                    node.intensity = scaled
                    applyLightIntensity(
                        lights = lights,
                        instance = instance,
                        type = lights.getType(instance),
                        value = scaled,
                    )
                }
            }
            val inner = target.inner ?: node.innerCone
            val outer = target.outer ?: node.outerCone
            val hasConeUpdate = target.inner != null || target.outer != null
            val hasConeChanged = inner != node.innerCone || outer != node.outerCone
            if (hasConeUpdate && hasConeChanged) {
                node.innerCone = inner
                node.outerCone = outer
                lights.setSpotLightCone(
                    instance,
                    node.innerCone,
                    node.outerCone,
                )
            }
        }
        target.clearPending()
    }

    fun initializeRoutes(pointers: List<String>, lightNodes: List<LightNode>) {
        routes = pointers.map { pointer -> buildRoute(pointer, lightNodes) }.toTypedArray()
        lightUpdates = lightTargets.values.toList()
    }

    fun applyProperties(properties: List<Property>) {
        properties.forEach { property ->
            when (val route = routes[property.index]) {
                PropertyRoute.Ignored -> Unit
                PropertyRoute.Saturation -> findFirstComponent(property)?.let(look::setSaturation)
                PropertyRoute.CameraFov -> findFirstComponent(property)?.let { fov ->
                    val lens = activeCamera ?: return@let
                    stage.setLens(
                        yfovRadians = fov,
                        near = lens.near,
                        far = lens.far,
                    )
                }
                is PropertyRoute.Light -> findFirstComponent(property)?.let { value ->
                    route.target.updateField(route.field, value)
                }
                is PropertyRoute.MaterialOverride -> applyMaterialOverride(route, property)
            }
        }
        lightUpdates.forEach(::applyLightUpdate)
    }

    companion object {
        private val FOUR_PI = Math.PI.times(4).toFloat()

        fun applyLightIntensity(
            lights: LightManager,
            instance: Int,
            type: LightManager.Type,
            value: Float,
        ) {
            when (type) {
                LightManager.Type.DIRECTIONAL, LightManager.Type.SUN -> lights.setIntensity(instance, value)
                LightManager.Type.SPOT, LightManager.Type.FOCUSED_SPOT -> {
                    lights.setIntensityCandela(instance, value / FOUR_PI)
                }
                else -> lights.setIntensityCandela(instance, value)
            }
        }
    }
}

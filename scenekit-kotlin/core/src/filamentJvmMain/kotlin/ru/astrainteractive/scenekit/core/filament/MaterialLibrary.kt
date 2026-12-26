package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine
import com.google.android.filament.Material
import com.google.android.filament.Material.CompilerPriorityQueue
import com.google.android.filament.MaterialInstance
import com.google.android.filament.Texture
import com.google.android.filament.TextureSampler
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.material.model.MeshKind
import ru.astrainteractive.scenekit.core.material.model.UniformSpec
import java.util.IdentityHashMap

internal class MaterialLibrary(
    private val engine: Engine,
    val catalog: MaterialCatalog,
    val instanceUploader: InstanceTextureUploader,
    private val logger: SceneLogger,
) : AutoCloseable {
    private val sharedInstances = HashMap<String, MaterialInstance?>()
    private val everyInstance = mutableListOf<MaterialInstance>()
    private val parameterPresence = IdentityHashMap<Material, HashMap<String, Boolean>>()
    private val repeatSampler = TextureSampler(
        TextureSampler.MinFilter.LINEAR_MIPMAP_LINEAR,
        TextureSampler.MagFilter.LINEAR,
        TextureSampler.WrapMode.REPEAT,
    )

    val textureStore: MaterialTextureStore
        get() = catalog.textureStore

    val compileTracker: MaterialCompileTracker
        get() = catalog.compileTracker

    private fun hasParameter(material: Material, name: String): Boolean {
        val cached = parameterPresence.getOrPut(material) { HashMap() }
        return cached.getOrPut(name) { material.hasParameter(name) }
    }

    private fun writeUniform(
        instance: MaterialInstance,
        spec: UniformSpec,
        values: FloatArray,
    ) {
        if (!hasParameter(instance.material, spec.name)) return
        when (spec.type) {
            "float" -> instance.setParameter(spec.name, values.getOrElse(0) { 0f })
            "float3" -> instance.setParameter(
                spec.name,
                values.getOrElse(0) { 0f },
                values.getOrElse(1) { 0f },
                values.getOrElse(2) { 0f },
            )
            "float4" -> instance.setParameter(
                spec.name,
                values.getOrElse(0) { 0f },
                values.getOrElse(1) { 0f },
                values.getOrElse(2) { 0f },
                values.getOrElse(3) { 1f },
            )
        }
    }

    fun instantiate(
        id: String,
        kind: MeshKind,
        instanceTransforms: Texture?,
        instanceSampler: TextureSampler? = null,
    ): MaterialInstance? {
        val state = catalog.resolveState(id) ?: return null
        val shader = catalog.resolveShader(
            params = state.params,
            kind = kind,
            priority = CompilerPriorityQueue.HIGH,
        )
        if (shader == null) {
            logger.warn(LOG_TAG, "material variant missing: $id $kind")
            return null
        }
        val material = shader.material
        val instance = material.createInstance(shader.file)
        state.specs.values.forEach { spec ->
            writeUniform(
                instance = instance,
                spec = spec,
                values = state.values.getValue(spec.name),
            )
        }
        state.params.samplers
            .filter { sampler -> sampler.type == MaterialCatalog.SAMPLER_ARRAY }
            .forEach { sampler ->
                if (hasParameter(material, sampler.name)) {
                    instance.setParameter(
                        sampler.name,
                        textureStore.resolveImageArray(sampler),
                        repeatSampler,
                    )
                }
            }
        if (instanceTransforms != null && instanceSampler != null && hasParameter(material, INSTANCE_TRANSFORMS)) {
            instance.setParameter(
                INSTANCE_TRANSFORMS,
                instanceTransforms,
                instanceSampler,
            )
        }
        state.instances += instance
        everyInstance += instance
        return instance
    }

    fun resolveSharedInstance(id: String, kind: MeshKind): MaterialInstance? {
        return sharedInstances.getOrPut("$id|$kind") {
            instantiate(
                id = id,
                kind = kind,
                instanceTransforms = null,
            )
        }
    }

    fun release(id: String, instance: MaterialInstance) {
        catalog.resolveState(id)?.instances?.remove(instance)
        everyInstance.remove(instance)
        engine.destroyMaterialInstance(instance)
    }

    fun findUniform(id: String, path: String): MaterialUniform? {
        val state = catalog.resolveState(id) ?: return null
        val uniform = state.params.paths[path] ?: return null
        val spec = state.specs[uniform] ?: return null
        return state.uniforms.getOrPut(uniform) { MaterialUniform(state, spec) }
    }

    fun setUniform(uniform: MaterialUniform, value: FloatArray) {
        if (!uniform.update(value)) return
        uniform.state.instances.forEach { instance ->
            writeUniform(
                instance = instance,
                spec = uniform.spec,
                values = value,
            )
        }
    }

    fun setMotionUniforms(instance: MaterialInstance, values: FloatArray) {
        if (!hasParameter(instance.material, MOTION_UNIFORMS)) return
        instance.setParameter(
            MOTION_UNIFORMS,
            MaterialInstance.FloatElement.FLOAT4,
            values,
            0,
            values.size / FLOAT4_SIZE,
        )
    }

    override fun close() {
        compileTracker.close()
        everyInstance.forEach(engine::destroyMaterialInstance)
        everyInstance.clear()
        parameterPresence.clear()
        instanceUploader.close()
        textureStore.close()
    }

    private companion object {
        const val LOG_TAG = "SceneKitMaterial"
        const val INSTANCE_TRANSFORMS = "instanceTransforms"
        const val MOTION_UNIFORMS = "motion"
        const val FLOAT4_SIZE = 4
    }
}

package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFEngine
import cnames.structs.SKFMaterial
import cnames.structs.SKFMaterialInstance
import cnames.structs.SKFTexture
import kotlinx.cinterop.CPointer
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.filamentapple.SKFCompileHigh
import ru.astrainteractive.scenekit.filamentapple.SKFCompileLow
import ru.astrainteractive.scenekit.filamentapple.SKFSamplerLinearMipmapRepeat
import ru.astrainteractive.scenekit.filamentapple.SKFVariantAll
import ru.astrainteractive.scenekit.filamentapple.SKFVariantDirectionalLighting
import ru.astrainteractive.scenekit.filamentapple.SKFVariantDynamicLighting
import ru.astrainteractive.scenekit.filamentapple.SKFVariantFog
import ru.astrainteractive.scenekit.filamentapple.skf_instance_create
import ru.astrainteractive.scenekit.filamentapple.skf_instance_destroy
import ru.astrainteractive.scenekit.filamentapple.skf_instance_material
import ru.astrainteractive.scenekit.filamentapple.skf_instance_set_float
import ru.astrainteractive.scenekit.filamentapple.skf_instance_set_float3
import ru.astrainteractive.scenekit.filamentapple.skf_instance_set_float4
import ru.astrainteractive.scenekit.filamentapple.skf_instance_set_texture
import ru.astrainteractive.scenekit.filamentapple.skf_material_compile
import ru.astrainteractive.scenekit.filamentapple.skf_material_has_parameter
import ru.astrainteractive.scenekit.filamentapple.skf_material_is_unlit

internal enum class MeshKind(val shaderKinds: List<String>) {
    IMPORTED(listOf("mesh", "generated")),
    GENERATED(listOf("generated")),
}

internal class MaterialLibrary(
    private val engine: CPointer<SKFEngine>,
    private val folder: SceneFolder,
    private val paramsRoot: String,
    private val compileVariants: CompileVariants,
    private val textures: MaterialTextures,
) {
    private val materials = HashMap<String, CPointer<SKFMaterial>?>()
    private val states = HashMap<String, MaterialState?>()
    private val sharedInstances = HashMap<String, CPointer<SKFMaterialInstance>?>()
    private val everyInstance = ArrayList<CPointer<SKFMaterialInstance>>()

    fun findBlending(id: String): String = findState(id)?.params?.blending.orEmpty()

    fun prepare(id: String, kind: MeshKind) {
        val state = findState(id) ?: return
        resolveShader(state.params, kind)
    }

    fun resolveShared(id: String, kind: MeshKind): CPointer<SKFMaterialInstance>? {
        val key = "$id|$kind"
        if (sharedInstances.containsKey(key)) return sharedInstances[key]
        val instance = instantiate(id, kind)
        sharedInstances[key] = instance
        return instance
    }

    fun findUniform(id: String, path: String): MaterialUniform? {
        val state = findState(id) ?: return null
        val name = state.params.paths[path] ?: return null
        val spec = state.specs[name] ?: return null
        return state.uniforms.getOrPut(name) { MaterialUniform(state, spec) }
    }

    fun updateUniform(uniform: MaterialUniform, value: FloatArray) {
        val state = uniform.state
        if (state.values[uniform.spec.name]?.contentEquals(value) == true) return
        state.values[uniform.spec.name] = value
        state.instances.forEach { instance -> write(instance, uniform.spec, value) }
    }

    fun close() {
        everyInstance.forEach { instance -> skf_instance_destroy(engine, instance) }
        everyInstance.clear()
        textures.close()
    }

    private fun instantiate(id: String, kind: MeshKind): CPointer<SKFMaterialInstance>? {
        val state = findState(id) ?: return null
        val shader = resolveShader(state.params, kind)
        if (shader == null) {
            logScene("material variant missing: $id $kind")
            return null
        }
        val instance = skf_instance_create(shader.material, shader.file) ?: return null
        state.specs.values.forEach { spec -> write(instance, spec, state.values[spec.name] ?: spec.initial) }
        state.params.samplers
            .filter { sampler -> sampler.type == SAMPLER_2D_ARRAY && skf_material_has_parameter(shader.material, sampler.name) }
            .forEach { sampler ->
                val texture: CPointer<SKFTexture> = textures.resolveImageArray(sampler)
                skf_instance_set_texture(instance, sampler.name, texture, SKFSamplerLinearMipmapRepeat)
            }
        state.instances += instance
        everyInstance += instance
        return instance
    }

    private fun write(instance: CPointer<SKFMaterialInstance>, spec: UniformSpec, values: FloatArray) {
        if (!skf_material_has_parameter(skf_instance_material(instance), spec.name)) return
        fun at(index: Int, fallback: Float = 0f): Float = values.getOrElse(index) { fallback }
        when (spec.type) {
            "float" -> skf_instance_set_float(instance, spec.name, at(0))
            "float3" -> skf_instance_set_float3(instance, spec.name, at(0), at(1), at(2))
            "float4" -> skf_instance_set_float4(instance, spec.name, at(0), at(1), at(2), at(3, 1f))
        }
    }

    private fun resolveShader(params: MaterialParams, kind: MeshKind): ShaderMaterial? {
        return kind.shaderKinds
            .mapNotNull(params.shaders::get)
            .firstNotNullOfOrNull { file -> resolveMaterial(params, file)?.let { material -> ShaderMaterial(file, material) } }
    }

    private fun resolveMaterial(params: MaterialParams, file: String): CPointer<SKFMaterial>? {
        if (materials.containsKey(file)) return materials[file]
        val path = "materials/$file.filamat"
        val key = params.shaderKeys[file] ?: "${folder.name}/$file"
        val material = SceneKitRuntime.resolveMaterial(key) { folder.readOrNull(path) { readByteArray() } }
        if (material != null) compile(material) else logScene("material file missing: $path")
        materials[file] = material
        return material
    }

    private fun compile(material: CPointer<SKFMaterial>) {
        val applicable = if (skf_material_is_unlit(material)) FOG else ALL
        val constants = compileVariants.firstFrameConstants and applicable
        CONSTANT_VARIANTS.filter { bit -> constants and bit != 0u }.forEach { bit ->
            skf_material_compile(material, SKFCompileLow, compileVariants.scene and bit.inv())
        }
        skf_material_compile(material, SKFCompileHigh, compileVariants.firstFrame)
        if (compileVariants.firstFrame != compileVariants.scene) {
            skf_material_compile(material, SKFCompileLow, compileVariants.scene)
        }
    }

    private fun findState(id: String): MaterialState? {
        if (states.containsKey(id)) return states[id]
        val path = "$paramsRoot/$id.params.json"
        val params = folder.readOrNull(path) { readUtf8() }?.let(::parseMaterialParams)
        if (params == null) logScene("material params missing: $path")
        val state = params?.let(::MaterialState)
        states[id] = state
        return state
    }

    private class ShaderMaterial(val file: String, val material: CPointer<SKFMaterial>)

    private companion object {
        const val SAMPLER_2D_ARRAY = "sampler2dArray"
        val FOG = SKFVariantFog
        val ALL = SKFVariantAll
        val CONSTANT_VARIANTS = listOf(SKFVariantDirectionalLighting, SKFVariantDynamicLighting, FOG)
    }
}

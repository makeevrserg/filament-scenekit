package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFEngine
import cnames.structs.SKFMaterial
import kotlinx.cinterop.CPointer
import kotlinx.cinterop.addressOf
import kotlinx.cinterop.usePinned
import ru.astrainteractive.scenekit.filamentapple.skf_engine_astc_supported
import ru.astrainteractive.scenekit.filamentapple.skf_engine_create
import ru.astrainteractive.scenekit.filamentapple.skf_engine_max_texture_size
import ru.astrainteractive.scenekit.filamentapple.skf_material_create

internal object SceneKitRuntime {
    val engine: CPointer<SKFEngine> = checkNotNull(skf_engine_create()) { "Filament could not create a Metal engine" }
    val isAstcSupported: Boolean by lazy { skf_engine_astc_supported(engine) }
    val maxTextureSize: Int by lazy { skf_engine_max_texture_size(engine).toInt() }
    private val materials = HashMap<String, CPointer<SKFMaterial>>()

    fun resolveMaterial(key: String, load: () -> ByteArray?): CPointer<SKFMaterial>? {
        materials[key]?.let { cached -> return cached }
        val payload = load() ?: return null
        val material = payload.usePinned { pinned ->
            skf_material_create(engine, pinned.addressOf(0), payload.size.toULong())
        } ?: return null
        materials[key] = material
        return material
    }
}

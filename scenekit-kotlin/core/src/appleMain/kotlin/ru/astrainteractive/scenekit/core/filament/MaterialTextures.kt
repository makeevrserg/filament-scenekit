package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFEngine
import cnames.structs.SKFTexture
import kotlinx.cinterop.CPointer
import kotlinx.cinterop.refTo
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.filamentapple.SKFTextureAstcRGBA
import ru.astrainteractive.scenekit.filamentapple.SKFTextureAstcSRGB
import ru.astrainteractive.scenekit.filamentapple.SKFTextureFormat
import ru.astrainteractive.scenekit.filamentapple.SKFTextureRGBA8
import ru.astrainteractive.scenekit.filamentapple.SKFTextureSRGB8A8
import ru.astrainteractive.scenekit.filamentapple.skf_texture_create
import ru.astrainteractive.scenekit.filamentapple.skf_texture_destroy
import ru.astrainteractive.scenekit.filamentapple.skf_texture_generate_mipmaps
import ru.astrainteractive.scenekit.filamentapple.skf_texture_set_image
import sceneapi.v1.SceneDescription

internal class MaterialTextures(
    private val engine: CPointer<SKFEngine>,
    private val folder: SceneFolder,
    description: SceneDescription,
) {
    private val textureUris: List<String> = description.texture_uris
    private val bakedTextureUris: List<String> = description.baked_texture_uris
    private val bakedAstcTextureUris: List<String> = description.baked_astc_texture_uris
    private val imageArrays = HashMap<SamplerSpec, CPointer<SKFTexture>>()
    private val everyTexture = ArrayList<CPointer<SKFTexture>>()
    private val fallbackArray: CPointer<SKFTexture> by lazy { buildSolidArray() }

    fun resolveImageArray(sampler: SamplerSpec): CPointer<SKFTexture> {
        return imageArrays.getOrPut(sampler) { buildImageArray(sampler) }
    }

    fun close() {
        everyTexture.forEach { texture -> skf_texture_destroy(engine, texture) }
        everyTexture.clear()
        imageArrays.clear()
    }

    private fun buildImageArray(sampler: SamplerSpec): CPointer<SKFTexture> {
        if (sampler.textures.isEmpty()) return fallbackArray
        val layers = loadAstcLayers(sampler)
        if (layers != null) return uploadAstcArray(sampler, layers)
        val format = if (sampler.srgb) SKFTextureSRGB8A8 else SKFTextureRGBA8
        val texture = createTexture(sampler.width, sampler.height, sampler.textures.size, MAX_LEVELS, format, true)
        sampler.textures.forEachIndexed { layer, index ->
            val pixels = loadBakedLayer(sampler, index) ?: loadEncodedLayer(sampler, index)
            skf_texture_set_image(
                engine,
                texture,
                0u,
                0u,
                0u,
                layer.toUInt(),
                sampler.width.toUInt(),
                sampler.height.toUInt(),
                1u,
                pixels.refTo(0),
                pixels.size.toULong(),
                SKFTextureRGBA8,
            )
        }
        skf_texture_generate_mipmaps(engine, texture)
        return texture
    }

    private fun loadAstcLayers(sampler: SamplerSpec): List<List<ByteArray>>? {
        if (!SceneKitRuntime.isAstcSupported) return null
        return sampler.textures.map { index ->
            val uri = bakedAstcTextureUris.getOrNull(index)?.takeIf(String::isNotEmpty) ?: return null
            val file = folder.readOrNull(uri) { readByteArray() } ?: return null
            Ktx2.readAstcLevels(file, sampler.width, sampler.height, sampler.srgb) ?: run {
                logScene("baked ASTC image $uri does not fit ${sampler.width}x${sampler.height} srgb=${sampler.srgb}")
                return null
            }
        }
    }

    private fun uploadAstcArray(sampler: SamplerSpec, layers: List<List<ByteArray>>): CPointer<SKFTexture> {
        val format = if (sampler.srgb) SKFTextureAstcSRGB else SKFTextureAstcRGBA
        val texture = createTexture(sampler.width, sampler.height, layers.size, layers[0].size, format, false)
        layers.forEachIndexed { layer, levels ->
            levels.forEachIndexed { level, data ->
                skf_texture_set_image(
                    engine,
                    texture,
                    level.toUInt(),
                    0u,
                    0u,
                    layer.toUInt(),
                    Ktx2.computeLevelSize(sampler.width, level).toUInt(),
                    Ktx2.computeLevelSize(sampler.height, level).toUInt(),
                    1u,
                    data.refTo(0),
                    data.size.toULong(),
                    format,
                )
            }
        }
        return texture
    }

    private fun loadBakedLayer(sampler: SamplerSpec, index: Int): ByteArray? {
        val uri = bakedTextureUris.getOrNull(index)?.takeIf(String::isNotEmpty) ?: return null
        val file = folder.readOrNull(uri) { readByteArray() } ?: return null
        return Ktx2.readBakedRgba(file, sampler.width, sampler.height)
    }

    private fun loadEncodedLayer(sampler: SamplerSpec, index: Int): ByteArray {
        val white = buildWhite(sampler.width, sampler.height)
        val uri = textureUris.getOrNull(index)?.takeIf(String::isNotEmpty) ?: return white
        val bytes = folder.readOrNull(uri) { readByteArray() }
        if (bytes == null) {
            logScene("image missing: $uri")
            return white
        }
        return decodeRgbaImage(bytes, sampler.width, sampler.height) ?: white.also {
            logScene("image $uri does not decode to ${sampler.width}x${sampler.height}")
        }
    }

    private fun buildSolidArray(): CPointer<SKFTexture> {
        val texture = createTexture(1, 1, 1, 1, SKFTextureRGBA8, false)
        val white = buildWhite(1, 1)
        skf_texture_set_image(
            engine,
            texture,
            0u,
            0u,
            0u,
            0u,
            1u,
            1u,
            1u,
            white.refTo(0),
            white.size.toULong(),
            SKFTextureRGBA8,
        )
        return texture
    }

    private fun createTexture(
        width: Int,
        height: Int,
        depth: Int,
        levels: Int,
        format: SKFTextureFormat,
        isMipmappable: Boolean,
    ): CPointer<SKFTexture> {
        val texture = skf_texture_create(
            engine,
            width.toUInt(),
            height.toUInt(),
            depth.toUInt(),
            levels.toUByte(),
            format,
            true,
            isMipmappable,
        )
        return checkNotNull(texture) { "Filament could not allocate a ${width}x$height texture" }.also(everyTexture::add)
    }

    private fun buildWhite(width: Int, height: Int): ByteArray = ByteArray(width * height * RGBA_BYTES) { -1 }

    private companion object {
        const val MAX_LEVELS = 0xFF
        const val RGBA_BYTES = 4
    }
}

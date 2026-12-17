package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFEngine
import cnames.structs.SKFTexture
import kotlinx.cinterop.CPointer
import kotlinx.cinterop.refTo
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.material.model.SamplerSpec
import ru.astrainteractive.scenekit.core.util.computeLevelSize
import ru.astrainteractive.scenekit.core.util.readAstcLevels
import ru.astrainteractive.scenekit.core.util.readBakedRgba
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
    private val runtime: SceneKitRuntime,
    private val folder: SceneFolder,
    description: SceneDescription,
) {
    private val textureUris: List<String> = description.texture_uris
    private val bakedTextureUris: List<String> = description.baked_texture_uris
    private val bakedAstcTextureUris: List<String> = description.baked_astc_texture_uris
    private val imageArrays = HashMap<SamplerSpec, CPointer<SKFTexture>>()
    private val everyTexture = ArrayList<CPointer<SKFTexture>>()
    private val fallbackArray: CPointer<SKFTexture> by lazy { buildSolidArray() }

    private fun buildWhite(width: Int, height: Int): ByteArray = ByteArray(width * height * RGBA_BYTES) { -1 }

    private fun buildTexture(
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
        val allocated = checkNotNull(texture) { "Filament could not allocate a ${width}x$height texture" }
        everyTexture += allocated
        return allocated
    }

    private fun uploadImage(
        texture: CPointer<SKFTexture>,
        level: Int,
        layer: Int,
        width: Int,
        height: Int,
        pixels: ByteArray,
        format: SKFTextureFormat,
    ) {
        skf_texture_set_image(
            engine,
            texture,
            level.toUInt(),
            0u,
            0u,
            layer.toUInt(),
            width.toUInt(),
            height.toUInt(),
            1u,
            pixels.refTo(0),
            pixels.size.toULong(),
            format,
        )
    }

    private fun buildSolidArray(): CPointer<SKFTexture> {
        val texture = buildTexture(
            width = 1,
            height = 1,
            depth = 1,
            levels = 1,
            format = SKFTextureRGBA8,
            isMipmappable = false,
        )
        uploadImage(
            texture = texture,
            level = 0,
            layer = 0,
            width = 1,
            height = 1,
            pixels = buildWhite(1, 1),
            format = SKFTextureRGBA8,
        )
        return texture
    }

    private fun loadAstcLayers(sampler: SamplerSpec): List<List<ByteArray>>? {
        if (!runtime.isAstcSupported) return null
        return sampler.textures.map { index ->
            val uri = bakedAstcTextureUris.getOrNull(index)?.takeIf(String::isNotEmpty) ?: return null
            val file = folder.readOrNull(uri) { readByteArray() } ?: return null
            val levels = readAstcLevels(
                ktx = file,
                width = sampler.width,
                height = sampler.height,
                isSrgb = sampler.srgb,
            )
            if (levels == null) {
                logScene("baked ASTC image $uri does not fit ${sampler.width}x${sampler.height} srgb=${sampler.srgb}")
                return null
            }
            levels
        }
    }

    private fun loadBakedLayer(sampler: SamplerSpec, index: Int): ByteArray? {
        val uri = bakedTextureUris.getOrNull(index)?.takeIf(String::isNotEmpty) ?: return null
        val file = folder.readOrNull(uri) { readByteArray() } ?: return null
        return readBakedRgba(
            ktx = file,
            width = sampler.width,
            height = sampler.height,
        )
    }

    private fun loadEncodedLayer(sampler: SamplerSpec, index: Int): ByteArray {
        val white = buildWhite(sampler.width, sampler.height)
        val uri = textureUris.getOrNull(index)?.takeIf(String::isNotEmpty) ?: return white
        val bytes = folder.readOrNull(uri) { readByteArray() }
        if (bytes == null) {
            logScene("image missing: $uri")
            return white
        }
        val pixels = decodeRgbaImage(
            bytes = bytes,
            width = sampler.width,
            height = sampler.height,
        )
        if (pixels == null) {
            logScene("image $uri does not decode to ${sampler.width}x${sampler.height}")
            return white
        }
        return pixels
    }

    private fun buildImageArray(sampler: SamplerSpec): CPointer<SKFTexture> {
        if (sampler.textures.isEmpty()) return fallbackArray
        val layers = loadAstcLayers(sampler)
        if (layers != null) {
            val astcFormat = if (sampler.srgb) SKFTextureAstcSRGB else SKFTextureAstcRGBA
            val astcTexture = buildTexture(
                width = sampler.width,
                height = sampler.height,
                depth = layers.size,
                levels = layers[0].size,
                format = astcFormat,
                isMipmappable = false,
            )
            layers.forEachIndexed { layer, levels ->
                levels.forEachIndexed { level, data ->
                    uploadImage(
                        texture = astcTexture,
                        level = level,
                        layer = layer,
                        width = computeLevelSize(sampler.width, level),
                        height = computeLevelSize(sampler.height, level),
                        pixels = data,
                        format = astcFormat,
                    )
                }
            }
            return astcTexture
        }
        val format = if (sampler.srgb) SKFTextureSRGB8A8 else SKFTextureRGBA8
        val texture = buildTexture(
            width = sampler.width,
            height = sampler.height,
            depth = sampler.textures.size,
            levels = MAX_LEVELS,
            format = format,
            isMipmappable = true,
        )
        sampler.textures.forEachIndexed { layer, index ->
            uploadImage(
                texture = texture,
                level = 0,
                layer = layer,
                width = sampler.width,
                height = sampler.height,
                pixels = loadBakedLayer(sampler, index) ?: loadEncodedLayer(sampler, index),
                format = SKFTextureRGBA8,
            )
        }
        skf_texture_generate_mipmaps(engine, texture)
        return texture
    }

    fun resolveImageArray(sampler: SamplerSpec): CPointer<SKFTexture> {
        return imageArrays.getOrPut(sampler) { buildImageArray(sampler) }
    }

    fun close() {
        everyTexture.forEach { texture -> skf_texture_destroy(engine, texture) }
        everyTexture.clear()
        imageArrays.clear()
    }

    private companion object {
        const val MAX_LEVELS = 0xFF
        const val RGBA_BYTES = 4
    }
}

package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine
import com.google.android.filament.Texture
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.yield
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.folder.okio.readDirectOrNull
import ru.astrainteractive.scenekit.core.image.api.ImageDecoder
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.material.model.AstcArray
import ru.astrainteractive.scenekit.core.material.model.AstcBlockSize
import ru.astrainteractive.scenekit.core.material.model.AstcImage
import ru.astrainteractive.scenekit.core.material.model.Ktx2Header
import ru.astrainteractive.scenekit.core.material.model.PendingLayer
import ru.astrainteractive.scenekit.core.material.model.SamplerSpec
import ru.astrainteractive.scenekit.core.pacing.util.formatMillis
import ru.astrainteractive.scenekit.core.util.computeMipLevelSize
import ru.astrainteractive.scenekit.core.util.readAstcImage
import ru.astrainteractive.scenekit.core.util.sliceRegion
import ru.astrainteractive.scenekit.core.util.toDirectByteBuffer
import java.nio.ByteBuffer
import java.nio.ByteOrder
import kotlin.time.TimeSource

internal class MaterialTextureStore(
    private val sceneEngine: SceneEngine,
    private val folder: SceneFolder,
    private val textureUris: List<String>,
    private val bakedTextureUris: List<String>,
    private val bakedAstcTextureUris: List<String>,
    private val decoder: ImageDecoder,
    private val logger: SceneLogger,
) : AutoCloseable {
    private val engine: Engine = sceneEngine.engine
    private val imageArrays = HashMap<String, Texture>()
    private val everyTexture = mutableListOf<Texture>()
    private val fallbackArray: Texture by lazy {
        val texture = Texture.Builder()
            .width(1)
            .height(1)
            .depth(1)
            .levels(1)
            .sampler(Texture.Sampler.SAMPLER_2D_ARRAY)
            .format(Texture.InternalFormat.RGBA8)
            .usage(Texture.Usage.DEFAULT)
            .build(engine)
        val descriptor = Texture.PixelBufferDescriptor(
            ByteArray(RGBA_BYTES) { -1 }.toDirectByteBuffer(),
            Texture.Format.RGBA,
            Texture.Type.UBYTE,
        )
        texture.setImage(
            engine,
            0,
            0,
            0,
            0,
            1,
            1,
            1,
            descriptor,
        )
        everyTexture += texture
        texture
    }

    private fun buildImageArrayKey(sampler: SamplerSpec): String {
        return "${sampler.srgb}:${sampler.width}x${sampler.height}:${sampler.textures}"
    }

    private fun readAstcLayer(sampler: SamplerSpec, textureIndex: Int): AstcImage? {
        val uri = bakedAstcTextureUris.getOrNull(textureIndex)?.takeIf(String::isNotEmpty) ?: return null
        val file = folder.readDirectOrNull(uri) ?: return null
        val image = readAstcImage(
            file = file,
            width = sampler.width,
            height = sampler.height,
            isSrgb = sampler.srgb,
        )
        if (image == null) {
            val space = if (sampler.srgb) "sRGB" else "linear"
            val message = "baked ASTC image $uri does not fit " +
                "${sampler.width}x${sampler.height} $space ASTC (4x4/6x6/8x8) with a full mip chain"
            logger.warn(LOG_TAG, message)
            return null
        }
        return image
    }

    private fun buildHomogeneousAstcArray(sampler: SamplerSpec, layers: List<AstcImage?>): AstcArray? {
        if (layers.isEmpty()) return null
        val valid = layers.filterNotNull()
        if (valid.size != layers.size) return null
        val blockSize = valid.first().blockSize
        val hasMixedBlocks = valid.any { image -> image.blockSize != blockSize }
        if (hasMixedBlocks) {
            logger.warn(LOG_TAG, "baked ASTC array ${sampler.name} mixes block sizes; falling back to RGBA")
            return null
        }
        if (!sceneEngine.isAstcBlockSupported(blockSize)) {
            val message = "GPU does not support ASTC ${blockSize.label} for ${sampler.name}; falling back to RGBA"
            logger.warn(LOG_TAG, message)
            return null
        }
        return AstcArray(blockSize = blockSize, layers = valid)
    }

    private fun readAstcArray(sampler: SamplerSpec): AstcArray? {
        if (sampler.textures.isEmpty()) return null
        val isAnyAstcSupported = AstcBlockSize.entries.any(sceneEngine::isAstcBlockSupported)
        if (!isAnyAstcSupported) return null
        val layers = sampler.textures.map { textureIndex ->
            readAstcLayer(sampler, textureIndex) ?: return null
        }
        return buildHomogeneousAstcArray(sampler, layers)
    }

    private fun resolveAstcCompressedType(
        blockSize: AstcBlockSize,
        isSrgb: Boolean,
    ): Texture.CompressedType = when (blockSize) {
        AstcBlockSize.B4X4 -> if (isSrgb) {
            Texture.CompressedType.SRGB8_ALPHA8_ASTC_4x4
        } else {
            Texture.CompressedType.RGBA_ASTC_4x4
        }
        AstcBlockSize.B6X6 -> if (isSrgb) {
            Texture.CompressedType.SRGB8_ALPHA8_ASTC_6x6
        } else {
            Texture.CompressedType.RGBA_ASTC_6x6
        }
        AstcBlockSize.B8X8 -> if (isSrgb) {
            Texture.CompressedType.SRGB8_ALPHA8_ASTC_8x8
        } else {
            Texture.CompressedType.RGBA_ASTC_8x8
        }
    }

    private fun resolveAstcInternalFormat(
        blockSize: AstcBlockSize,
        isSrgb: Boolean,
    ): Texture.InternalFormat = when (blockSize) {
        AstcBlockSize.B4X4 -> if (isSrgb) {
            Texture.InternalFormat.SRGB8_ALPHA8_ASTC_4x4
        } else {
            Texture.InternalFormat.RGBA_ASTC_4x4
        }
        AstcBlockSize.B6X6 -> if (isSrgb) {
            Texture.InternalFormat.SRGB8_ALPHA8_ASTC_6x6
        } else {
            Texture.InternalFormat.RGBA_ASTC_6x6
        }
        AstcBlockSize.B8X8 -> if (isSrgb) {
            Texture.InternalFormat.SRGB8_ALPHA8_ASTC_8x8
        } else {
            Texture.InternalFormat.RGBA_ASTC_8x8
        }
    }

    private fun uploadAstcArray(sampler: SamplerSpec, array: AstcArray): Texture {
        val compressedType = resolveAstcCompressedType(array.blockSize, sampler.srgb)
        val internalFormat = resolveAstcInternalFormat(array.blockSize, sampler.srgb)
        val texture = Texture.Builder()
            .width(sampler.width)
            .height(sampler.height)
            .depth(array.layers.size)
            .levels(array.layers.first().levels.size)
            .sampler(Texture.Sampler.SAMPLER_2D_ARRAY)
            .format(internalFormat)
            .usage(Texture.Usage.DEFAULT)
            .build(engine)
        array.layers.forEachIndexed { layer, image ->
            image.levels.forEachIndexed { level, data ->
                val descriptor = Texture.PixelBufferDescriptor(
                    data,
                    compressedType,
                    data.remaining(),
                )
                texture.setImage(
                    engine,
                    level,
                    0,
                    0,
                    layer,
                    computeMipLevelSize(sampler.width, level),
                    computeMipLevelSize(sampler.height, level),
                    1,
                    descriptor,
                )
            }
        }
        everyTexture += texture
        return texture
    }

    private fun readBakedLayer(sampler: SamplerSpec, textureIndex: Int): ByteBuffer? {
        val uri = bakedTextureUris.getOrNull(textureIndex)?.takeIf(String::isNotEmpty) ?: return null
        val file = folder.readDirectOrNull(uri)?.order(ByteOrder.LITTLE_ENDIAN) ?: return null
        val hasSize = file.remaining() > Ktx2Header.LEVEL_LENGTH_AT
        val hasHeader = hasSize && Ktx2Header.IDENTIFIER.indices.all { at -> file.get(at) == Ktx2Header.IDENTIFIER[at] }
        val isUncompressed = hasHeader && file.getInt(Ktx2Header.SUPERCOMPRESSION_AT) == 0
        val width = if (isUncompressed) file.getInt(Ktx2Header.WIDTH_AT) else -1
        val height = if (isUncompressed) file.getInt(Ktx2Header.HEIGHT_AT) else -1
        val length = if (isUncompressed) file.getLong(Ktx2Header.LEVEL_LENGTH_AT) else -1L
        val expectedBytes = sampler.width.toLong() * sampler.height * RGBA_BYTES
        val isValid = isUncompressed && width == sampler.width && height == sampler.height && length == expectedBytes
        if (!isValid) {
            logger.warn(LOG_TAG, "baked image $uri does not fit ${sampler.width}x${sampler.height} RGBA8")
            return null
        }
        val offset = file.getLong(Ktx2Header.LEVEL_INDEX_AT).toInt()
        return file.sliceRegion(offset, length.toInt())
    }

    private fun decodeLayer(sampler: SamplerSpec, textureIndex: Int): ByteBuffer {
        val uri = textureUris.getOrNull(textureIndex)?.takeIf(String::isNotEmpty)
        val decodedPixels = if (uri != null) {
            val bytes = folder.readOrNull(uri) { readByteArray() }
            if (bytes == null) {
                logger.warn(LOG_TAG, "image missing: $uri")
                null
            } else {
                val image = decoder.decode(bytes)
                val hasWrongSize = image != null && (image.width != sampler.width || image.height != sampler.height)
                if (hasWrongSize) {
                    val message = "image $uri is ${image.width}x${image.height}, " +
                        "array expects ${sampler.width}x${sampler.height}"
                    logger.warn(LOG_TAG, message)
                    null
                } else {
                    image?.pixels
                }
            }
        } else {
            null
        }
        val pixels = decodedPixels ?: ByteArray(sampler.width * sampler.height * RGBA_BYTES) { -1 }
        return pixels.toDirectByteBuffer()
    }

    private fun buildRgbaImageArray(sampler: SamplerSpec, layers: List<ByteBuffer?>): Texture {
        val format = if (sampler.srgb) Texture.InternalFormat.SRGB8_A8 else Texture.InternalFormat.RGBA8
        val texture = Texture.Builder()
            .width(sampler.width)
            .height(sampler.height)
            .depth(sampler.textures.size)
            .levels(MIP_LEVELS)
            .sampler(Texture.Sampler.SAMPLER_2D_ARRAY)
            .format(format)
            .usage(Texture.Usage.DEFAULT or Texture.Usage.GEN_MIPMAPPABLE)
            .build(engine)
        layers.forEachIndexed { layer, pixels ->
            if (pixels == null) return@forEachIndexed
            val descriptor = Texture.PixelBufferDescriptor(
                pixels,
                Texture.Format.RGBA,
                Texture.Type.UBYTE,
            )
            texture.setImage(
                engine,
                0,
                0,
                0,
                layer,
                sampler.width,
                sampler.height,
                1,
                descriptor,
            )
        }
        texture.generateMipmaps(engine)
        everyTexture += texture
        return texture
    }

    private suspend fun preloadRgbaImageArrays(
        rgbaSamplers: List<SamplerSpec>,
        dispatcher: CoroutineDispatcher,
    ) {
        val layersList = coroutineScope {
            rgbaSamplers
                .map { sampler ->
                    async(dispatcher) {
                        sampler.textures.mapTo(ArrayList(sampler.textures.size)) { textureIndex ->
                            readBakedLayer(sampler, textureIndex)
                        }
                    }
                }
                .awaitAll()
        }
        val layers = LinkedHashMap<SamplerSpec, ArrayList<ByteBuffer?>>(rgbaSamplers.size)
        rgbaSamplers.forEachIndexed { index, sampler -> layers[sampler] = layersList[index] }
        val pending = layers.flatMap { (sampler, pixels) ->
            pixels.indices
                .filter { layer -> pixels[layer] == null }
                .map { layer -> PendingLayer(sampler, layer) }
        }
        if (pending.isNotEmpty()) {
            val decoded = coroutineScope {
                pending
                    .map { layer ->
                        async(dispatcher) { decodeLayer(layer.sampler, layer.sampler.textures[layer.layer]) }
                    }
                    .awaitAll()
            }
            pending.forEachIndexed { position, layer ->
                layers.getValue(layer.sampler)[layer.layer] = decoded[position]
            }
        }
        rgbaSamplers.forEach { sampler ->
            imageArrays[buildImageArrayKey(sampler)] = buildRgbaImageArray(sampler, layers.getValue(sampler))
            yield()
        }
    }

    suspend fun preloadImageArrays(samplers: List<SamplerSpec>, dispatcher: CoroutineDispatcher) {
        val wanted = samplers
            .distinctBy(::buildImageArrayKey)
            .filter { sampler -> sampler.textures.isNotEmpty() && buildImageArrayKey(sampler) !in imageArrays }
        if (wanted.isEmpty()) return
        val isAnyAstcSupported = AstcBlockSize.entries.any(sceneEngine::isAstcBlockSupported)
        val readStart = TimeSource.Monotonic.markNow()
        val compressedList = if (!isAnyAstcSupported) {
            List(wanted.size) { null }
        } else {
            val layersBySampler = coroutineScope {
                val deferredBySampler = wanted.map { sampler ->
                    sampler.textures.map { textureIndex ->
                        async(dispatcher) { readAstcLayer(sampler, textureIndex) }
                    }
                }
                deferredBySampler.map { deferredLayers -> deferredLayers.awaitAll() }
            }
            wanted.zip(layersBySampler) { sampler, layers ->
                buildHomogeneousAstcArray(sampler, layers)
            }
        }
        val readDuration = readStart.elapsedNow()
        val uploadStart = TimeSource.Monotonic.markNow()
        val rgbaSamplers = mutableListOf<SamplerSpec>()
        wanted.forEachIndexed { index, sampler ->
            val array = compressedList[index]
            if (array != null) {
                imageArrays[buildImageArrayKey(sampler)] = uploadAstcArray(sampler, array)
                yield()
            } else {
                rgbaSamplers += sampler
            }
        }
        val uploadDuration = uploadStart.elapsedNow()
        val layerCount = wanted.sumOf { sampler -> sampler.textures.size }
        val message = "scene=${folder.name} arrays=${wanted.size} layers=$layerCount " +
            "astcRead=${readDuration.formatMillis()}ms astcUpload=${uploadDuration.formatMillis()}ms"
        logger.info(LOG_TAG, message)
        if (rgbaSamplers.isNotEmpty()) preloadRgbaImageArrays(rgbaSamplers, dispatcher)
    }

    fun resolveImageArray(sampler: SamplerSpec): Texture {
        return imageArrays.getOrPut(buildImageArrayKey(sampler)) {
            if (sampler.textures.isEmpty()) return@getOrPut fallbackArray
            readAstcArray(sampler)?.let { array ->
                return@getOrPut uploadAstcArray(sampler, array)
            }
            val layers = sampler.textures.map { index -> readBakedLayer(sampler, index) ?: decodeLayer(sampler, index) }
            buildRgbaImageArray(sampler, layers)
        }
    }

    override fun close() {
        everyTexture.forEach(engine::destroyTexture)
        everyTexture.clear()
    }

    private companion object {
        const val LOG_TAG = "SceneKitTexture"
        const val MIP_LEVELS = 0xff
        const val RGBA_BYTES = 4
    }
}

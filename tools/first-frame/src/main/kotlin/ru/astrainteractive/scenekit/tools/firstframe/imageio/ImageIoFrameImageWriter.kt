package ru.astrainteractive.scenekit.tools.firstframe.imageio

import okio.Buffer
import okio.FileSystem
import okio.IOException
import okio.Path
import okio.Path.Companion.toPath
import okio.buffer
import ru.astrainteractive.scenekit.core.model.SceneCapture
import ru.astrainteractive.scenekit.tools.firstframe.api.FrameImageWriter
import ru.astrainteractive.scenekit.tools.firstframe.model.FirstFrameImageError
import ru.astrainteractive.scenekit.tools.firstframe.model.FirstFrameUnknownError
import ru.astrainteractive.scenekit.tools.firstframe.model.ImageFormat
import ru.astrainteractive.scenekit.tools.firstframe.util.toPackedRgb
import java.awt.image.BufferedImage
import javax.imageio.IIOImage
import javax.imageio.ImageIO
import javax.imageio.ImageWriteParam
import javax.imageio.stream.MemoryCacheImageOutputStream
import kotlin.Result.Companion.success
import kotlin.uuid.Uuid

internal class ImageIoFrameImageWriter(private val fileSystem: FileSystem) : FrameImageWriter {
    private fun encodeImage(image: BufferedImage, imageFormat: ImageFormat): Buffer {
        val encoded = Buffer()
        val writer = ImageIO.getImageWritersByFormatName(imageFormat.name).next()
        val parameters = writer.defaultWriteParam
        if (imageFormat == ImageFormat.JPEG) {
            parameters.compressionMode = ImageWriteParam.MODE_EXPLICIT
            parameters.compressionQuality = JPEG_QUALITY
        }
        try {
            MemoryCacheImageOutputStream(encoded.outputStream()).use { output ->
                writer.output = output
                writer.write(null, IIOImage(image, null, null), parameters)
            }
        } finally {
            writer.dispose()
        }
        return encoded
    }

    private fun replaceFile(content: Buffer, path: Path) {
        val temporaryPath = "$path.${Uuid.random()}.part".toPath()
        val temporarySink = fileSystem.sink(temporaryPath, mustCreate = true)
        try {
            temporarySink.buffer().use { sink -> sink.writeAll(content) }
            fileSystem.atomicMove(temporaryPath, path)
        } finally {
            fileSystem.delete(temporaryPath, mustExist = false)
        }
    }

    override fun writeImage(
        capture: SceneCapture,
        imageFormat: ImageFormat,
        imagePath: Path
    ): Result<Unit> {
        return runCatching {
            val image = BufferedImage(capture.width, capture.height, BufferedImage.TYPE_INT_RGB)
            image.setRGB(
                0,
                0,
                capture.width,
                capture.height,
                capture.toPackedRgb(),
                0,
                capture.width
            )
            replaceFile(encodeImage(image, imageFormat), imagePath)
        }.fold(
            onSuccess = ::success,
            onFailure = { t ->
                val error = when (t) {
                    is IOException -> FirstFrameImageError("Could not write $imagePath: ${t.message}", t)
                    else -> FirstFrameUnknownError("Could not write $imagePath: $t", t)
                }
                Result.failure(error)
            }
        )
    }

    private companion object {
        const val JPEG_QUALITY = 0.95f
    }
}

package ru.astrainteractive.scenekit.core.filament

import kotlinx.cinterop.addressOf
import kotlinx.cinterop.reinterpret
import kotlinx.cinterop.usePinned
import platform.CoreFoundation.CFDataCreate
import platform.CoreFoundation.CFRelease
import platform.CoreGraphics.CGBitmapContextCreate
import platform.CoreGraphics.CGColorSpaceCreateWithName
import platform.CoreGraphics.CGColorSpaceRelease
import platform.CoreGraphics.CGContextDrawImage
import platform.CoreGraphics.CGContextRelease
import platform.CoreGraphics.CGImageAlphaInfo
import platform.CoreGraphics.CGImageGetHeight
import platform.CoreGraphics.CGImageGetWidth
import platform.CoreGraphics.CGImageRef
import platform.CoreGraphics.CGImageRelease
import platform.CoreGraphics.CGRectMake
import platform.CoreGraphics.kCGColorSpaceSRGB
import platform.ImageIO.CGImageSourceCreateImageAtIndex
import platform.ImageIO.CGImageSourceCreateWithData

private const val RGBA_BYTES = 4
private const val COLOR_CHANNELS = 3
private const val MAX_CHANNEL = 255

private fun drawImage(image: CGImageRef, width: Int, height: Int): ByteArray? {
    val bytesPerRow = width * RGBA_BYTES
    val pixels = ByteArray(bytesPerRow * height)
    val colorSpace = CGColorSpaceCreateWithName(kCGColorSpaceSRGB) ?: return null
    val isDrawn = pixels.usePinned { pinned ->
        val context = CGBitmapContextCreate(
            pinned.addressOf(0),
            width.toULong(),
            height.toULong(),
            Byte.SIZE_BITS.toULong(),
            bytesPerRow.toULong(),
            colorSpace,
            CGImageAlphaInfo.kCGImageAlphaPremultipliedLast.value,
        )
        if (context != null) {
            val bounds = CGRectMake(
                0.0,
                0.0,
                width.toDouble(),
                height.toDouble(),
            )
            CGContextDrawImage(
                context,
                bounds,
                image,
            )
            CGContextRelease(context)
        }
        context != null
    }
    CGColorSpaceRelease(colorSpace)
    return pixels.takeIf { isDrawn }
}

private fun unpremultiply(pixels: ByteArray) {
    for (pixel in pixels.indices step RGBA_BYTES) {
        val alpha = pixels[pixel + COLOR_CHANNELS].toInt() and MAX_CHANNEL
        if (alpha == 0 || alpha == MAX_CHANNEL) continue
        for (channel in 0 until COLOR_CHANNELS) {
            val premultiplied = pixels[pixel + channel].toInt() and MAX_CHANNEL
            val straight = (premultiplied * MAX_CHANNEL + alpha / 2) / alpha
            pixels[pixel + channel] = minOf(MAX_CHANNEL, straight).toByte()
        }
    }
}

internal fun decodeRgbaImage(bytes: ByteArray, width: Int, height: Int): ByteArray? {
    if (bytes.isEmpty()) return null
    val data = bytes.usePinned { pinned ->
        CFDataCreate(
            null,
            pinned.addressOf(0).reinterpret(),
            bytes.size.toLong(),
        )
    } ?: return null
    val source = CGImageSourceCreateWithData(data, null)
    CFRelease(data)
    source ?: return null
    val image = CGImageSourceCreateImageAtIndex(
        source,
        0u,
        null,
    )
    CFRelease(source)
    image ?: return null
    val pixels = try {
        val isExpectedWidth = CGImageGetWidth(image).toInt() == width
        val isExpectedHeight = CGImageGetHeight(image).toInt() == height
        if (!isExpectedWidth || !isExpectedHeight) return null
        drawImage(
            image = image,
            width = width,
            height = height,
        )
    } finally {
        CGImageRelease(image)
    }
    return pixels?.also(::unpremultiply)
}

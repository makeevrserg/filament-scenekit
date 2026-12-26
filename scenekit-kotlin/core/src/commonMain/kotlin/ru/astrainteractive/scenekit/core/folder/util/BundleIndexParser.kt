package ru.astrainteractive.scenekit.core.folder.util

import okio.IOException
import ru.astrainteractive.scenekit.core.folder.api.BundleByteSource
import ru.astrainteractive.scenekit.core.folder.model.BundleCompression
import ru.astrainteractive.scenekit.core.folder.model.BundleEntry
import ru.astrainteractive.scenekit.core.folder.model.BundleIndex
import ru.astrainteractive.scenekit.core.folder.model.BundleStream

private const val BUNDLE_MAGIC = "SKB1"
private const val BUNDLE_VERSION = 1
private const val HEADER_BYTES = 16
private const val STREAM_RECORD_BYTES = 24
private const val ENTRY_HEADER_BYTES = 12
private const val COMPRESSION_RAW = 0
private const val COMPRESSION_ZSTD = 1
private const val BYTE_MASK = 0xFF
private const val MAX_COUNT = 1_000_000L

private fun requireRange(
    bytes: ByteArray,
    offset: Int,
    count: Int,
) {
    val remaining = bytes.size - offset
    if (offset < 0 || count < 0 || remaining < count) throw IOException("Truncated scene bundle")
}

private fun decodeCompression(code: Int): BundleCompression {
    return when (code) {
        COMPRESSION_RAW -> BundleCompression.RAW
        COMPRESSION_ZSTD -> BundleCompression.ZSTD
        else -> throw IOException("Unknown scene bundle compression code: $code")
    }
}

private fun readU16Le(bytes: ByteArray, offset: Int): Int {
    requireRange(
        bytes = bytes,
        offset = offset,
        count = 2,
    )
    val low = bytes[offset].toInt() and BYTE_MASK
    val high = bytes[offset + 1].toInt() and BYTE_MASK
    return low or (high shl 8)
}

private fun readU32Le(bytes: ByteArray, offset: Int): Long {
    requireRange(
        bytes = bytes,
        offset = offset,
        count = 4,
    )
    val b0 = (bytes[offset].toInt() and BYTE_MASK).toLong()
    val b1 = (bytes[offset + 1].toInt() and BYTE_MASK).toLong() shl 8
    val b2 = (bytes[offset + 2].toInt() and BYTE_MASK).toLong() shl 16
    val b3 = (bytes[offset + 3].toInt() and BYTE_MASK).toLong() shl 24
    return b0 or b1 or b2 or b3
}

private fun readI64Le(bytes: ByteArray, offset: Int): Long {
    requireRange(
        bytes = bytes,
        offset = offset,
        count = 8,
    )
    val low = readU32Le(bytes, offset)
    val high = readU32Le(bytes, offset + 4)
    return low or (high shl 32)
}

private fun readCheckedInt(value: Long, field: String): Int {
    if (value < 0L || value > Int.MAX_VALUE.toLong()) {
        throw IOException("Scene bundle $field exceeds integer limit: $value")
    }
    return value.toInt()
}

private fun readStreamRecord(
    bytes: ByteArray,
    offset: Int,
    totalBundleSize: Long,
): BundleStream {
    requireRange(
        bytes = bytes,
        offset = offset,
        count = STREAM_RECORD_BYTES,
    )
    val compression = decodeCompression(bytes[offset].toInt() and BYTE_MASK)
    val dataOffset = readI64Le(bytes, offset + 4)
    val compressedLength = readCheckedInt(readU32Le(bytes, offset + 12), "compressedLength")
    val uncompressedLength = readCheckedInt(readU32Le(bytes, offset + 16), "uncompressedLength")
    val isRawMismatch = compression == BundleCompression.RAW && compressedLength != uncompressedLength
    if (isRawMismatch) throw IOException("Scene bundle raw stream size mismatch")
    val endOffset = dataOffset + compressedLength.toLong()
    val isOutOfBounds = dataOffset < 0L || endOffset < dataOffset || endOffset > totalBundleSize
    if (isOutOfBounds) throw IOException("Scene bundle stream out of bounds")
    return BundleStream(
        compression = compression,
        dataOffset = dataOffset,
        compressedLength = compressedLength,
        uncompressedLength = uncompressedLength,
    )
}

private fun readEntryRecord(
    bytes: ByteArray,
    offset: Int,
    streams: List<BundleStream>,
): BundleEntry {
    requireRange(
        bytes = bytes,
        offset = offset,
        count = ENTRY_HEADER_BYTES,
    )
    val pathLength = readU16Le(bytes, offset)
    val streamIndex = readU16Le(bytes, offset + 2)
    val entryOffset = readCheckedInt(readU32Le(bytes, offset + 4), "entryOffset")
    val length = readCheckedInt(readU32Le(bytes, offset + 8), "entryLength")
    val pathStart = offset + ENTRY_HEADER_BYTES
    requireRange(
        bytes = bytes,
        offset = pathStart,
        count = pathLength,
    )
    val path = bytes.decodeToString(pathStart, pathStart + pathLength)
    val stream = streams.getOrNull(streamIndex)
        ?: throw IOException("Scene bundle entry $path references invalid stream $streamIndex")
    val endOffset = entryOffset.toLong() + length.toLong()
    if (endOffset > stream.uncompressedLength.toLong()) {
        throw IOException("Scene bundle entry $path out of stream bounds")
    }
    return BundleEntry(
        path = path,
        streamIndex = streamIndex,
        offset = entryOffset,
        length = length,
    )
}

private fun parseEntryTable(
    bytes: ByteArray,
    startOffset: Int,
    entryCount: Int,
    streams: List<BundleStream>,
): Map<String, BundleEntry> {
    var cursor = startOffset
    val entriesMinBytes = entryCount.toLong() * ENTRY_HEADER_BYTES.toLong()
    if (entriesMinBytes > bytes.size.minus(cursor).toLong()) throw IOException("Truncated scene bundle")
    val entries = HashMap<String, BundleEntry>(entryCount)
    repeat(entryCount) {
        val entry = readEntryRecord(
            bytes = bytes,
            offset = cursor,
            streams = streams,
        )
        val pathLength = readU16Le(bytes, cursor)
        cursor += ENTRY_HEADER_BYTES + pathLength
        entries[entry.path] = entry
    }
    return entries
}

internal fun readBundleIndex(source: BundleByteSource): BundleIndex {
    val totalSize = source.size
    if (totalSize < HEADER_BYTES.toLong()) throw IOException("Truncated scene bundle")
    val header = source.readAt(0L, HEADER_BYTES)
    val magic = header.decodeToString(0, 4)
    if (magic != BUNDLE_MAGIC) throw IOException("Invalid scene bundle magic: $magic")
    val version = readU16Le(header, 4)
    if (version != BUNDLE_VERSION) throw IOException("Unsupported scene bundle version: $version")
    val streamCountLong = readU32Le(header, 8)
    val entryCountLong = readU32Le(header, 12)
    if (streamCountLong > MAX_COUNT || entryCountLong > MAX_COUNT) {
        throw IOException("Scene bundle table count exceeds limit")
    }
    val streamCount = streamCountLong.toInt()
    val entryCount = entryCountLong.toInt()
    val streamsTableBytes = readCheckedInt(streamCountLong * STREAM_RECORD_BYTES.toLong(), "streamTable")
    val entryTableStart = HEADER_BYTES.toLong() + streamsTableBytes.toLong()
    if (entryTableStart > totalSize) throw IOException("Truncated scene bundle")
    val streamTable = source.readAt(HEADER_BYTES.toLong(), streamsTableBytes)
    val streams = ArrayList<BundleStream>(streamCount)
    repeat(streamCount) { index ->
        streams.add(readStreamRecord(streamTable, index * STREAM_RECORD_BYTES, totalSize))
    }
    val payloadOffset = streams.minOfOrNull(BundleStream::dataOffset) ?: totalSize
    if (payloadOffset < entryTableStart || payloadOffset > totalSize) {
        throw IOException("Scene bundle entry table bounds invalid")
    }
    val entryTableLength = readCheckedInt(payloadOffset - entryTableStart, "entryTable")
    val entryBytes = source.readAt(entryTableStart, entryTableLength)
    val entries = parseEntryTable(
        bytes = entryBytes,
        startOffset = 0,
        entryCount = entryCount,
        streams = streams,
    )
    return BundleIndex(streams, entries)
}

internal fun readBundleIndex(bytes: ByteArray): BundleIndex {
    val memorySource = object : BundleByteSource {
        override val size: Long = bytes.size.toLong()

        override fun readAt(offset: Long, length: Int): ByteArray {
            val end = offset + length.toLong()
            if (offset < 0L || length < 0 || end < offset || end > size) {
                throw IOException("Truncated scene bundle")
            }
            return bytes.copyOfRange(offset.toInt(), end.toInt())
        }

        override fun close() = Unit
    }
    return readBundleIndex(memorySource)
}

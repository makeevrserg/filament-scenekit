@file:Suppress("FunctionNaming")

package ru.astrainteractive.scenekit.core.folder.okio

import okio.Buffer
import okio.FileSystem
import okio.IOException
import okio.Path.Companion.toOkioPath
import ru.astrainteractive.scenekit.core.folder.api.BundleByteSource
import ru.astrainteractive.scenekit.core.folder.model.MaterialProfile
import java.nio.file.Files
import kotlin.test.Test
import kotlin.test.assertContentEquals
import kotlin.test.assertEquals
import kotlin.test.assertTrue

class SceneBundleArchiveTest {
    private fun encodeRawBundle(streams: List<List<TestBundleFile>>): EncodedTestBundle {
        val streamPayloads = ArrayList<ByteArray>(streams.size)
        val entries = ArrayList<TestBundleEntry>()
        streams.forEachIndexed { streamIndex, files ->
            val streamBuffer = Buffer()
            files.forEach { file ->
                val offset = streamBuffer.size.toInt()
                streamBuffer.write(file.content)
                entries += TestBundleEntry(
                    path = file.path,
                    streamIndex = streamIndex,
                    offset = offset,
                    length = file.content.size,
                )
            }
            streamPayloads += streamBuffer.readByteArray()
        }
        val entriesBytes = entries.sumOf { entry -> 12 + entry.path.encodeToByteArray().size }
        val payloadOffset = 16L + streams.size.toLong() * 24L + entriesBytes.toLong()
        val out = Buffer()
        out.writeUtf8("SKB1")
        out.writeShortLe(1)
        out.writeShortLe(0)
        out.writeIntLe(streams.size)
        out.writeIntLe(entries.size)
        var dataOffset = payloadOffset
        val streamOffsets = ArrayList<Long>(streams.size)
        streamPayloads.forEach { payload ->
            streamOffsets += dataOffset
            out.writeByte(0)
            out.writeByte(0)
            out.writeByte(0)
            out.writeByte(0)
            out.writeLongLe(dataOffset)
            out.writeIntLe(payload.size)
            out.writeIntLe(payload.size)
            out.writeIntLe(0)
            dataOffset += payload.size.toLong()
        }
        entries.forEach { entry ->
            val pathBytes = entry.path.encodeToByteArray()
            out.writeShortLe(pathBytes.size)
            out.writeShortLe(entry.streamIndex)
            out.writeIntLe(entry.offset)
            out.writeIntLe(entry.length)
            out.write(pathBytes)
        }
        streamPayloads.forEach(out::write)
        return EncodedTestBundle(
            bytes = out.readByteArray(),
            payloadOffset = payloadOffset,
            streamOffsets = streamOffsets,
        )
    }

    @Test
    fun GIVEN_multi_stream_bundle_WHEN_reading_single_stream_THEN_reads_only_index_and_target_stream() {
        val manifestBytes = """{"scene":"demo"}""".encodeToByteArray()
        val meshBytes = ByteArray(1024) { index -> (index % 97).toByte() }
        val astcBytes = ByteArray(2048) { index -> ((index * 5) and 0xFF).toByte() }
        val encoded = encodeRawBundle(
            listOf(
                listOf(TestBundleFile("packed/manifest.json", manifestBytes)),
                listOf(TestBundleFile("packed/meshes/cube_0.skmesh", meshBytes)),
                listOf(TestBundleFile("packed/astc/0.ktx2", astcBytes)),
            ),
        )
        val source = RecordingBundleByteSource(encoded.bytes)
        val archive = SceneBundleArchive(
            source = source,
            materialProfile = MaterialProfile.MOBILE,
        )

        assertTrue(archive.exists("packed/manifest.json"))
        assertTrue(source.reads.all { read -> read.end <= encoded.payloadOffset })

        val readCountAfterIndex = source.reads.size
        val readManifest = archive.readSlice("packed/manifest.json") { bytes, offset, length ->
            bytes.copyOfRange(offset, offset + length)
        }
        assertContentEquals(manifestBytes, readManifest)
        assertEquals(readCountAfterIndex + 1, source.reads.size)
        assertEquals(encoded.streamOffsets[0], source.reads.last().offset)
        assertEquals(manifestBytes.size, source.reads.last().length)

        val cachedRead = archive.readSlice("packed/manifest.json") { bytes, offset, length ->
            bytes.copyOfRange(offset, offset + length)
        }
        assertContentEquals(manifestBytes, cachedRead)
        assertEquals(readCountAfterIndex + 1, source.reads.size)

        archive.releaseCache()
        assertEquals(1, source.closeCount)

        val readAstc = archive.readSlice("packed/astc/0.ktx2") { bytes, offset, length ->
            bytes.copyOfRange(offset, offset + length)
        }
        assertContentEquals(astcBytes, readAstc)
        val stream1Start = encoded.streamOffsets[1]
        val stream1End = stream1Start + meshBytes.size.toLong()
        assertTrue(source.reads.none { read -> read.offset < stream1End && read.end > stream1Start })
    }

    @Test
    fun GIVEN_bundle_file_on_disk_WHEN_read_via_scene_folder_THEN_returns_exact_slices_via_file_handle() {
        val dir = Files.createTempDirectory("scene-bundle-disk-test")
        val okioDir = dir.toOkioPath()
        try {
            val manifestText = """{"version":1}"""
            val astcBytes = ByteArray(512) { index -> (index * 11).toByte() }
            val encoded = encodeRawBundle(
                listOf(
                    listOf(TestBundleFile("packed/manifest.json", manifestText.encodeToByteArray())),
                    listOf(TestBundleFile("packed/astc/0.ktx2", astcBytes)),
                ),
            )
            val bundlePath = okioDir / "demo.sks"
            FileSystem.SYSTEM.write(bundlePath) { write(encoded.bytes) }

            val folder = SceneFolder(FileSystem.SYSTEM, bundlePath)
            assertEquals("demo", folder.name)
            assertEquals(manifestText, folder.readText("packed/manifest.json"))
            assertContentEquals(astcBytes, folder.readBytes("packed/astc/0.ktx2"))
            folder.releaseCache()
            assertContentEquals(astcBytes, folder.readBytes("packed/astc/0.ktx2"))
        } finally {
            FileSystem.SYSTEM.deleteRecursively(okioDir)
        }
    }

    private class TestBundleFile(
        val path: String,
        val content: ByteArray,
    )

    private class TestBundleEntry(
        val path: String,
        val streamIndex: Int,
        val offset: Int,
        val length: Int,
    )

    private class EncodedTestBundle(
        val bytes: ByteArray,
        val payloadOffset: Long,
        val streamOffsets: List<Long>,
    )

    private class ReadRange(
        val offset: Long,
        val length: Int,
    ) {
        val end: Long
            get() = offset + length.toLong()
    }

    private class RecordingBundleByteSource(
        private val data: ByteArray,
    ) : BundleByteSource {
        val reads = mutableListOf<ReadRange>()
        var closeCount = 0

        override val size: Long = data.size.toLong()

        override fun readAt(offset: Long, length: Int): ByteArray {
            val end = offset + length.toLong()
            if (offset < 0L || length < 0 || end > size) throw IOException("Out of bounds")
            reads += ReadRange(offset = offset, length = length)
            return data.copyOfRange(offset.toInt(), end.toInt())
        }

        override fun close() {
            closeCount += 1
        }
    }
}

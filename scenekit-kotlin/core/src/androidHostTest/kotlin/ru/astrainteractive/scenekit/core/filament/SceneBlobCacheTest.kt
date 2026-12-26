@file:Suppress("FunctionNaming")

package ru.astrainteractive.scenekit.core.filament

import okio.ByteString.Companion.encodeUtf8
import okio.FileMetadata
import okio.FileSystem
import okio.ForwardingFileSystem
import okio.Path
import okio.Path.Companion.toOkioPath
import ru.astrainteractive.scenekit.core.log.memory.NoOpSceneLogger
import java.nio.ByteBuffer
import java.nio.file.Files
import kotlin.test.Test
import kotlin.test.assertContentEquals
import kotlin.test.assertEquals
import kotlin.test.assertTrue

class SceneBlobCacheTest {
    private fun withTempDir(block: (Path) -> Unit) {
        val dir = Files.createTempDirectory("scene-blob-cache-test")
        val okioDir = dir.toOkioPath()
        try {
            block.invoke(okioDir)
        } finally {
            FileSystem.SYSTEM.deleteRecursively(okioDir)
        }
    }

    private fun wrapBuffer(bytes: ByteArray): ByteBuffer = ByteBuffer.wrap(bytes)

    private fun retrieveBytes(
        cache: SceneBlobCache,
        key: ByteArray,
        capacity: Int,
    ): RetrieveOutcome {
        val out = ByteBuffer.allocate(capacity)
        val size = cache.retrieve(wrapBuffer(key), out)
        val written = ByteArray(out.position())
        out.flip()
        out.get(written)
        return RetrieveOutcome(size = size, bytes = written)
    }

    @Test
    fun GIVEN_multiple_keys_WHEN_inserted_and_retrieved_THEN_returns_exact_bytes_per_key() {
        withTempDir { dir ->
            val writer = SceneBlobCache(
                fileSystem = FileSystem.SYSTEM,
                directory = dir,
                logger = NoOpSceneLogger,
            )
            val firstKey = "shader-key-alpha".encodeToByteArray()
            val firstValue = ByteArray(256) { index -> (index * 7).toByte() }
            val secondKey = "shader-key-beta".encodeToByteArray()
            val secondValue = ByteArray(512) { index -> (index * 13 + 3).toByte() }

            writer.insert(wrapBuffer(firstKey), wrapBuffer(firstValue))
            writer.insert(wrapBuffer(secondKey), wrapBuffer(secondValue))

            val reader = SceneBlobCache(
                fileSystem = FileSystem.SYSTEM,
                directory = dir,
                logger = NoOpSceneLogger,
            )
            val firstRead = retrieveBytes(reader, firstKey, capacity = 1024)
            val secondRead = retrieveBytes(reader, secondKey, capacity = 1024)
            val missingRead = retrieveBytes(reader, "missing".encodeToByteArray(), capacity = 1024)

            assertEquals(firstValue.size, firstRead.size)
            assertContentEquals(firstValue, firstRead.bytes)
            assertEquals(secondValue.size, secondRead.size)
            assertContentEquals(secondValue, secondRead.bytes)
            assertEquals(0, missingRead.size)
            assertTrue(reader.formatStats().contains("blobCacheHits=2"))
            assertTrue(reader.formatStats().contains("blobCacheMisses=1"))
        }
    }

    @Test
    fun GIVEN_value_larger_than_buffer_WHEN_retrieved_twice_THEN_first_returns_size_and_second_serves_from_memory() {
        withTempDir { dir ->
            val cache = SceneBlobCache(
                fileSystem = FileSystem.SYSTEM,
                directory = dir,
                logger = NoOpSceneLogger,
            )
            val key = "large-program-key".encodeToByteArray()
            val payload = ByteArray(4096) { index -> (index and 0xFF).toByte() }
            cache.insert(wrapBuffer(key), wrapBuffer(payload))

            val probe = retrieveBytes(cache, key, capacity = 64)
            assertEquals(payload.size, probe.size)
            assertEquals(0, probe.bytes.size)

            val blobFile = dir / "${"large-program-key".encodeUtf8().sha256().hex()}.blob"
            FileSystem.SYSTEM.delete(blobFile)

            val retry = retrieveBytes(cache, key, capacity = payload.size)
            assertEquals(payload.size, retry.size)
            assertContentEquals(payload, retry.bytes)
            assertTrue(cache.formatStats().contains("blobCacheHits=1"))
        }
    }

    @Test
    fun GIVEN_corrupt_blob_file_WHEN_retrieved_THEN_refuses_and_returns_zero() {
        withTempDir { dir ->
            val cache = SceneBlobCache(
                fileSystem = FileSystem.SYSTEM,
                directory = dir,
                logger = NoOpSceneLogger,
            )
            val key = "corrupt-key".encodeToByteArray()
            val payload = "valid-shader-binary".encodeToByteArray()
            cache.insert(wrapBuffer(key), wrapBuffer(payload))

            val blobFile = dir / "${"corrupt-key".encodeUtf8().sha256().hex()}.blob"
            val bytes = FileSystem.SYSTEM.read(blobFile) { readByteArray() }
            bytes[bytes.lastIndex] = (bytes[bytes.lastIndex].toInt() xor 0xFF).toByte()
            FileSystem.SYSTEM.write(blobFile) { write(bytes) }

            val reader = SceneBlobCache(
                fileSystem = FileSystem.SYSTEM,
                directory = dir,
                logger = NoOpSceneLogger,
            )
            val outcome = retrieveBytes(reader, key, capacity = 1024)
            assertEquals(0, outcome.size)
            assertTrue(reader.formatStats().contains("blobCacheRefused=1"))
        }
    }

    @Test
    fun GIVEN_directory_exceeding_limit_WHEN_new_blob_inserted_THEN_evicts_oldest_entries() {
        withTempDir { dir ->
            val cache = SceneBlobCache(
                fileSystem = FileSystem.SYSTEM,
                directory = dir,
                logger = NoOpSceneLogger,
                maxTotalBytes = 1200L,
            )
            val keyOldest = "key-1".encodeToByteArray()
            val keyMiddle = "key-2".encodeToByteArray()
            val keyNewest = "key-3".encodeToByteArray()
            val payload = ByteArray(500) { 42 }

            cache.insert(wrapBuffer(keyOldest), wrapBuffer(payload))
            val oldestFile = (dir / "${"key-1".encodeUtf8().sha256().hex()}.blob").toFile()
            oldestFile.setLastModified(1_000_000L)

            cache.insert(wrapBuffer(keyMiddle), wrapBuffer(payload))
            val middleFile = (dir / "${"key-2".encodeUtf8().sha256().hex()}.blob").toFile()
            middleFile.setLastModified(2_000_000L)

            cache.insert(wrapBuffer(keyNewest), wrapBuffer(payload))

            val reader = SceneBlobCache(
                fileSystem = FileSystem.SYSTEM,
                directory = dir,
                logger = NoOpSceneLogger,
                maxTotalBytes = 1200L,
            )
            assertEquals(0, retrieveBytes(reader, keyOldest, capacity = 1024).size)
            assertEquals(payload.size, retrieveBytes(reader, keyMiddle, capacity = 1024).size)
            assertEquals(payload.size, retrieveBytes(reader, keyNewest, capacity = 1024).size)
        }
    }

    @Test
    fun GIVEN_inserts_below_byte_limit_WHEN_inserting_repeatedly_THEN_scans_directory_at_most_once() {
        withTempDir { dir ->
            val countingFs = CountingFileSystem(FileSystem.SYSTEM)
            val cache = SceneBlobCache(
                fileSystem = countingFs,
                directory = dir,
                logger = NoOpSceneLogger,
                maxTotalBytes = 64L * 1024L,
            )
            val payload = ByteArray(256) { index -> index.toByte() }

            for (index in 0 until 10) {
                cache.insert(wrapBuffer("shader-$index".encodeToByteArray()), wrapBuffer(payload))
            }

            assertEquals(1, countingFs.listOrNullCalls)
            assertEquals(0, countingFs.blobMetadataCalls)
        }
    }

    private class CountingFileSystem(
        delegate: FileSystem,
    ) : ForwardingFileSystem(delegate) {
        var listOrNullCalls = 0
            private set
        var blobMetadataCalls = 0
            private set

        override fun listOrNull(dir: Path): List<Path>? {
            listOrNullCalls += 1
            return super.listOrNull(dir)
        }

        override fun metadataOrNull(path: Path): FileMetadata? {
            if (path.name.endsWith(".blob")) blobMetadataCalls += 1
            return super.metadataOrNull(path)
        }
    }

    private class RetrieveOutcome(
        val size: Int,
        val bytes: ByteArray,
    )
}

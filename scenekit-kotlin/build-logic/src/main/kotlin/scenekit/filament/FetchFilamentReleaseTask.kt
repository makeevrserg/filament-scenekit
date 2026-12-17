package scenekit.filament

import org.gradle.api.DefaultTask
import org.gradle.api.GradleException
import org.gradle.api.file.RegularFileProperty
import org.gradle.api.provider.Property
import org.gradle.api.tasks.CacheableTask
import org.gradle.api.tasks.Input
import org.gradle.api.tasks.OutputFile
import org.gradle.api.tasks.TaskAction
import java.nio.file.Files
import java.nio.file.StandardCopyOption

@CacheableTask
abstract class FetchFilamentReleaseTask : DefaultTask() {
    @get:Input
    abstract val filamentVersion: Property<String>

    @get:Input
    abstract val release: Property<FilamentAppleRelease>

    @get:Input
    abstract val sha256: Property<String>

    @get:OutputFile
    abstract val archiveFile: RegularFileProperty

    @TaskAction
    fun fetch() {
        val archive = archiveFile.get().asFile
        if (archive.isFile && archive.computeSha256() == sha256.get()) return
        val downloaded = fetchFilamentRelease(
            cacheDir = temporaryDir,
            version = filamentVersion.get(),
            asset = release.get().asset,
            logger = logger,
        )
        val actualSha256 = downloaded.computeSha256()
        if (actualSha256 != sha256.get()) {
            downloaded.delete()
            throw GradleException("${downloaded.name} has sha256 $actualSha256, expected ${sha256.get()}")
        }
        Files.move(
            downloaded.toPath(),
            archive.toPath(),
            StandardCopyOption.REPLACE_EXISTING,
        )
    }
}

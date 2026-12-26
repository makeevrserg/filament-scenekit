package ru.astrainteractive.scenekit.core.filament

import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Deferred
import kotlinx.coroutines.ExperimentalCoroutinesApi
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import java.util.concurrent.atomic.AtomicBoolean

internal class PreloadedCoreHandle(
    private val deferred: Deferred<LoadedCore>,
    private val folder: SceneFolder,
    private val logger: SceneLogger,
) {
    private val isClaimed = AtomicBoolean(false)

    @OptIn(ExperimentalCoroutinesApi::class)
    suspend fun awaitAndTakeOwnership(): LoadedCore {
        val loaded = try {
            deferred.await()
        } catch (t: Throwable) {
            cancelIfUnclaimed()
            throw t
        }
        if (!isClaimed.compareAndSet(false, true)) {
            throw CancellationException("Preloaded SkCore was already cancelled")
        }
        return loaded
    }

    @OptIn(ExperimentalCoroutinesApi::class)
    fun cancelIfUnclaimed() {
        if (isClaimed.get()) return
        deferred.cancel()
        deferred.invokeOnCompletion { t ->
            if (!isClaimed.compareAndSet(false, true)) return@invokeOnCompletion
            if (t == null) {
                try {
                    deferred.getCompleted().core.close()
                } catch (closeError: Throwable) {
                    logger.warn(LOG_TAG, "Failed to close cancelled preloaded SkCore", closeError)
                }
            }
            folder.releaseCache()
        }
    }

    private companion object {
        const val LOG_TAG = "SceneKitEngine"
    }
}

package ru.astrainteractive.scenekit.core.filament

import kotlinx.cinterop.autoreleasepool
import platform.CoreFoundation.CFRunLoopGetCurrent
import platform.CoreFoundation.CFRunLoopPerformBlock
import platform.CoreFoundation.CFRunLoopRef
import platform.CoreFoundation.CFRunLoopWakeUp
import platform.CoreFoundation.kCFRunLoopCommonModes
import platform.Foundation.NSDate
import platform.Foundation.NSDefaultRunLoopMode
import platform.Foundation.NSMachPort
import platform.Foundation.NSQualityOfServiceUserInteractive
import platform.Foundation.NSRunLoop
import platform.Foundation.NSThread
import platform.Foundation.distantFuture
import platform.Foundation.runMode
import platform.darwin.DISPATCH_TIME_FOREVER
import platform.darwin.dispatch_semaphore_create
import platform.darwin.dispatch_semaphore_signal
import platform.darwin.dispatch_semaphore_t
import platform.darwin.dispatch_semaphore_wait

internal object RenderLane {
    private const val THREAD_NAME = "scenekit-render"

    private val thread: LaneThread by lazy(::LaneThread)

    fun post(block: () -> Unit) {
        thread.post(block)
    }

    /** Holds the lane's state outside the object, whose initialisation lock the lane thread would otherwise wait on. */
    private class LaneThread {
        private var runLoop: CFRunLoopRef? = null

        fun post(block: () -> Unit) {
            CFRunLoopPerformBlock(runLoop, kCFRunLoopCommonModes) { autoreleasepool { block() } }
            CFRunLoopWakeUp(runLoop)
        }

        private fun loop(ready: dispatch_semaphore_t?) {
            runLoop = CFRunLoopGetCurrent()
            NSRunLoop.currentRunLoop.addPort(NSMachPort(), NSDefaultRunLoopMode)
            dispatch_semaphore_signal(ready)
            while (true) {
                autoreleasepool { NSRunLoop.currentRunLoop.runMode(NSDefaultRunLoopMode, NSDate.distantFuture) }
            }
        }

        init {
            val ready = dispatch_semaphore_create(0)
            val thread = NSThread { loop(ready) }
            thread.name = THREAD_NAME
            thread.qualityOfService = NSQualityOfServiceUserInteractive
            thread.start()
            dispatch_semaphore_wait(ready, DISPATCH_TIME_FOREVER)
        }
    }
}

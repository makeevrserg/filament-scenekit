package com.flipperdevices.scenekit.core.stats

internal class RenderBench {
    var tickNs = 0L
    var ffiNs = 0L
    var uploadNs = 0L
    var ffiBytes = 0L
    var ffiCalls = 0L
    var uploadBytes = 0L
    var instances = 0L

    fun clear() {
        tickNs = 0L
        ffiNs = 0L
        uploadNs = 0L
        ffiBytes = 0L
        ffiCalls = 0L
        uploadBytes = 0L
        instances = 0L
    }
}

package ru.astrainteractive.scenekit.tools.firstframe

import kotlinx.coroutines.runBlocking
import ru.astrainteractive.scenekit.tools.firstframe.di.RootModule
import ru.astrainteractive.scenekit.tools.firstframe.model.ExportFirstFrameResult
import ru.astrainteractive.scenekit.tools.firstframe.util.parseFirstFrameRequest
import kotlin.system.exitProcess

private const val EXIT_FAILURE = 1
private const val EXIT_USAGE = 2
private const val USAGE =
    "Usage: <scene.sks> <output.png|output.jpg> [--size <width>x<height>] [--binding <name>=<value>]..."

fun main(args: Array<String>) {
    val request = parseFirstFrameRequest(args.toList()).getOrElse { t ->
        System.err.println("${t.message}\n$USAGE")
        exitProcess(EXIT_USAGE)
    }
    val rootModule = RootModule()
    val result = runBlocking { rootModule.firstFrameModule.exportFirstFrameUseCase.invoke(request) }
    rootModule.sceneKitModule.runtime.close()
    when (result) {
        ExportFirstFrameResult.Exported -> println("Saved ${request.imagePath}")
        is ExportFirstFrameResult.InvalidBindings -> {
            System.err.println(result.t.message)
            exitProcess(EXIT_USAGE)
        }
        is ExportFirstFrameResult.Failed -> {
            System.err.println(result.t.message)
            exitProcess(EXIT_FAILURE)
        }
    }
}

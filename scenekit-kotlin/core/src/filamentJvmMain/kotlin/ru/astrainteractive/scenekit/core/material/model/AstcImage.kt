package ru.astrainteractive.scenekit.core.material.model

import java.nio.ByteBuffer

internal class AstcImage(
    val blockSize: AstcBlockSize,
    val levels: List<ByteBuffer>,
)

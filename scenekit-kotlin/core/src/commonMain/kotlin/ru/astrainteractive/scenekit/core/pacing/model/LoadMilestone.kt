package ru.astrainteractive.scenekit.core.pacing.model

internal enum class LoadMilestone {
    OPENED,
    BUILT,
    SURFACE_AVAILABLE,
    SWAP_CHAIN_BOUND,
    FIRST_DRAW,
    DRAWN_COMPILED,
    ALL_COMPILED,
    PRESENTED,
}

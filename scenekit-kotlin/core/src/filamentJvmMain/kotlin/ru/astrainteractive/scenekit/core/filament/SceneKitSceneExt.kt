package ru.astrainteractive.scenekit.core.filament

public fun SceneKitScene.play() {
    setPlaying(true)
}

public fun SceneKitScene.pause() {
    setPlaying(false)
}

public fun SceneKitScene.fire(name: String) {
    driver.executor.runOnLaneAfterLoad(driver.loading) {
        driver.target.renderer?.fire(name)
        driver.markDirty()
    }
}

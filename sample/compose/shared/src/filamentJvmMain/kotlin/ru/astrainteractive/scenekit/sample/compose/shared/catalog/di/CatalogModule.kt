package ru.astrainteractive.scenekit.sample.compose.shared.catalog.di

import com.arkivanov.decompose.ComponentContext
import ru.astrainteractive.scenekit.sample.compose.shared.catalog.component.CatalogComponent

internal class CatalogModule {
    val catalogComponentFactory = CatalogComponent.Factory(::buildCatalogComponent)

    private fun buildCatalogComponent(
        componentContext: ComponentContext,
        onSceneSelectedCallback: CatalogComponent.OnSceneSelectedCallback
    ): CatalogComponent {
        return CatalogComponent(componentContext = componentContext, onSceneSelectedCallback = onSceneSelectedCallback)
    }
}

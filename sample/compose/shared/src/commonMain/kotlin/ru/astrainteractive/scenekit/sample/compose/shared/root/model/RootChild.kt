package ru.astrainteractive.scenekit.sample.compose.shared.root.model

import ru.astrainteractive.scenekit.sample.compose.shared.catalog.component.CatalogComponent
import ru.astrainteractive.scenekit.sample.compose.shared.viewer.component.ViewerComponent

internal sealed interface RootChild {
    class Catalog(val catalogComponent: CatalogComponent) : RootChild

    class Viewer(val viewerComponent: ViewerComponent) : RootChild
}

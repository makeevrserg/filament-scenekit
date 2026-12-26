package ru.astrainteractive.scenekit.tools.firstframe.util

import ru.astrainteractive.scenekit.core.model.BindingSpec

internal fun BindingSpec.formatAcceptedValues(): String {
    return when (this) {
        is BindingSpec.Number -> "a number"
        is BindingSpec.Bool -> "true or false"
        is BindingSpec.Choice -> "one of ${options.joinToString()}"
        is BindingSpec.Trigger -> "a trigger, takes no value"
    }
}

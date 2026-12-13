package ru.astrainteractive.scenekit.core.manifest.util

import ru.astrainteractive.scenekit.core.model.BindingSpec
import sceneapi.v1.BindingDesc

internal fun BindingDesc.toBindingSpec(): BindingSpec? {
    number?.let { spec ->
        return BindingSpec.Number(
            name = name,
            default = spec.initial,
            min = spec.min,
            max = spec.max,
        )
    }
    flag?.let { spec -> return BindingSpec.Bool(name = name, default = spec.initial) }
    trigger?.let { return BindingSpec.Trigger(name) }
    choice?.let { spec ->
        return BindingSpec.Choice(
            name = name,
            default = spec.initial,
            options = spec.options,
        )
    }
    return null
}

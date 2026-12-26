package ru.astrainteractive.scenekit.tools.firstframe.util

import ru.astrainteractive.scenekit.core.model.BindingSpec
import ru.astrainteractive.scenekit.core.model.BindingValue
import ru.astrainteractive.scenekit.tools.firstframe.model.FirstFrameBindingError

internal fun parseBindingValue(spec: BindingSpec, raw: String): Result<BindingValue> {
    val value = when (spec) {
        is BindingSpec.Number -> raw.toDoubleOrNull()?.takeIf(Double::isFinite)?.let(BindingValue::Number)
        is BindingSpec.Bool -> raw.toBooleanStrictOrNull()?.let(BindingValue::Bool)
        is BindingSpec.Choice -> raw.takeIf(spec.options::contains)?.let(BindingValue::Text)
        is BindingSpec.Trigger -> null
    }
    if (value != null) return Result.success(value)
    val message = "Binding '${spec.name}' does not accept '$raw', it is ${spec.formatAcceptedValues()}"
    return Result.failure(FirstFrameBindingError(message))
}

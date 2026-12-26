package ru.astrainteractive.scenekit.tools.firstframe.util

import ru.astrainteractive.scenekit.core.model.BindingSpec
import ru.astrainteractive.scenekit.core.model.BindingValue
import ru.astrainteractive.scenekit.tools.firstframe.model.FirstFrameBindingError

internal fun resolveBindingValues(
    specs: List<BindingSpec>,
    rawBindings: Map<String, String>
): Result<Map<String, BindingValue>> {
    val specsByName = specs.associateBy(BindingSpec::name)
    val bindingValues = mutableMapOf<String, BindingValue>()
    val failures = mutableListOf<Throwable>()
    rawBindings.forEach { (name, raw) ->
        val spec = specsByName[name]
        val parsed = if (spec != null) {
            parseBindingValue(spec, raw)
        } else {
            Result.failure(FirstFrameBindingError("The scene has no binding '$name'"))
        }
        parsed
            .onSuccess { bindingValue -> bindingValues[name] = bindingValue }
            .onFailure(failures::add)
    }
    if (failures.isEmpty()) return Result.success(bindingValues)
    val available = specs.joinToString("\n") { spec -> "  ${spec.name}: ${spec.formatAcceptedValues()}" }
    val reasons = failures.joinToString("\n") { t -> t.message.orEmpty() }
    return Result.failure(FirstFrameBindingError("$reasons\nBindings of the scene:\n$available"))
}

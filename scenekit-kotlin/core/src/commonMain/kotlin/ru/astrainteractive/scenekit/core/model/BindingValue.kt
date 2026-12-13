package ru.astrainteractive.scenekit.core.model

public sealed interface BindingValue {
    public data class Number(val value: Double) : BindingValue

    public data class Bool(val value: Boolean) : BindingValue

    public data class Text(val value: String) : BindingValue
}

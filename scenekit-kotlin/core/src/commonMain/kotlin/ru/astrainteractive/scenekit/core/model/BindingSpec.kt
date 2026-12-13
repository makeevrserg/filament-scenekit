package ru.astrainteractive.scenekit.core.model

public sealed interface BindingSpec {
    public val name: String

    public data class Number(
        override val name: String,
        val default: Double,
        val min: Double,
        val max: Double,
    ) : BindingSpec

    public data class Bool(
        override val name: String,
        val default: Boolean,
    ) : BindingSpec

    public data class Choice(
        override val name: String,
        val default: String,
        val options: List<String>,
    ) : BindingSpec

    public data class Trigger(override val name: String) : BindingSpec
}

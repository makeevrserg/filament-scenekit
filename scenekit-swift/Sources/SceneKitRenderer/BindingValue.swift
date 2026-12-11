/// A value to set on a scene binding.
public enum BindingValue: Equatable {
    /// A value for a ``BindingSpec/bool(name:initial:)`` binding.
    case bool(Bool)
    /// A value for a ``BindingSpec/number(name:initial:min:max:)`` binding.
    case number(Double)
    /// A value for a ``BindingSpec/choice(name:initial:options:)`` binding.
    case text(String)
}

extension BindingSpec {
    internal static func fromDescription(_ binding: Sceneapi_V1_BindingDesc) -> BindingSpec? {
        switch binding.kind {
        case let .number(spec)?:
            .number(name: binding.name, initial: spec.initial, min: spec.min, max: spec.max)

        case let .flag(spec)?:
            .bool(name: binding.name, initial: spec.initial)

        case .trigger:
            .trigger(name: binding.name)

        case let .choice(spec)?:
            .choice(name: binding.name, initial: spec.initial, options: spec.options)

        case nil:
            nil
        }
    }
}

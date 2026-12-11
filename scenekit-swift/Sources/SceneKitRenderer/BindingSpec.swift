/// A scene binding and its initial value, as declared in the scene file.
public enum BindingSpec: Equatable {
    /// An on/off switch.
    case bool(name: String, initial: Bool)
    /// A choice between named options.
    case choice(name: String, initial: String, options: [String])
    /// A number in `min...max`.
    case number(name: String, initial: Double, min: Double, max: Double)
    /// A one-shot event, sent with ``SceneKitScene/fire(_:)``.
    case trigger(name: String)

    /// The binding name used by ``SceneKitScene/setBinding(_:_:)``.
    public var name: String {
        switch self {
        case let .bool(name, _):
            name

        case let .choice(name, _, _):
            name

        case let .number(name, _, _, _):
            name

        case let .trigger(name):
            name
        }
    }
}

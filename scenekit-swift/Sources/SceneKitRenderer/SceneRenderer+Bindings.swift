import Foundation
import SwiftProtobuf

extension SceneRenderer {
    internal func setBinding(_ name: String, _ value: BindingValue) {
        var command: Sceneapi_V1_Command = .init()
        switch value {
        case let .bool(flag):
            command.setBool = .with { binding in
                binding.id = name
                binding.value = flag
            }

        case let .number(number):
            command.setNumber = .with { binding in
                binding.id = name
                binding.value = number
            }

        case let .text(text):
            command.setText = .with { binding in
                binding.id = name
                binding.value = text
            }
        }
        send(command, what: "binding \(name)")
    }

    internal func fire(_ name: String) {
        var command: Sceneapi_V1_Command = .init()
        command.fire = .with { $0.id = name }
        send(command, what: "trigger \(name)")
    }

    internal func send(_ command: Sceneapi_V1_Command, what: String) {
        do {
            let bytes: Data = try command.serializedBytes()
            try core.command(command: bytes)
        } catch {
            print("\(what) refused: \(error)")
        }
    }
}

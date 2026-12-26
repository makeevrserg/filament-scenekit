import Foundation
import SwiftProtobuf

extension SceneRenderer {
    internal func applyBinding(_ name: String, _ value: BindingValue) throws {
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
        try execute(command)
    }

    internal func setBinding(_ name: String, _ value: BindingValue) {
        do {
            try applyBinding(name, value)
        } catch {
            print("binding \(name) refused: \(error)")
        }
    }

    internal func fire(_ name: String) {
        var command: Sceneapi_V1_Command = .init()
        command.fire = .with { $0.id = name }
        send(command, what: "trigger \(name)")
    }

    internal func send(_ command: Sceneapi_V1_Command, what: String) {
        do {
            try execute(command)
        } catch {
            print("\(what) refused: \(error)")
        }
    }

    private func execute(_ command: Sceneapi_V1_Command) throws {
        let bytes: Data = try command.serializedBytes()
        try core.command(command: bytes)
    }
}

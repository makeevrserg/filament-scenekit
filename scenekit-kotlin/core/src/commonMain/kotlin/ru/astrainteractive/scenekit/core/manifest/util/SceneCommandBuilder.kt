package ru.astrainteractive.scenekit.core.manifest.util

import ru.astrainteractive.scenekit.core.model.BindingValue
import sceneapi.v1.Command
import sceneapi.v1.Fire
import sceneapi.v1.Reset
import sceneapi.v1.SetBool
import sceneapi.v1.SetMotion
import sceneapi.v1.SetNumber
import sceneapi.v1.SetText

internal fun buildBindingCommand(name: String, value: BindingValue): Command {
    return when (value) {
        is BindingValue.Bool -> Command(set_bool = SetBool(name, value.value))
        is BindingValue.Number -> Command(set_number = SetNumber(name, value.value))
        is BindingValue.Text -> Command(set_text = SetText(name, value.value))
    }
}

internal fun buildFireCommand(name: String): Command = Command(fire = Fire(name))

internal fun buildResetCommand(): Command = Command(reset = Reset())

internal fun buildMotionCommand(datablocks: List<Int>): Command = Command(set_motion = SetMotion(datablocks))

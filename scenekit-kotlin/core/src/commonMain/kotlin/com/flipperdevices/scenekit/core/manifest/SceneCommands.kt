package com.flipperdevices.scenekit.core.manifest

import com.flipperdevices.scenekit.core.model.BindingValue
import sceneapi.v1.Command
import sceneapi.v1.Fire
import sceneapi.v1.Reset
import sceneapi.v1.SetBool
import sceneapi.v1.SetMotion
import sceneapi.v1.SetNumber
import sceneapi.v1.SetText

internal object SceneCommands {
    fun binding(name: String, value: BindingValue): Command = when (value) {
        is BindingValue.Bool -> Command(set_bool = SetBool(name, value.value))
        is BindingValue.Number -> Command(set_number = SetNumber(name, value.value))
        is BindingValue.Text -> Command(set_text = SetText(name, value.value))
    }

    fun fire(name: String): Command = Command(fire = Fire(name))

    fun reset(): Command = Command(reset = Reset())

    fun motion(datablocks: List<Int>): Command = Command(set_motion = SetMotion(datablocks))
}

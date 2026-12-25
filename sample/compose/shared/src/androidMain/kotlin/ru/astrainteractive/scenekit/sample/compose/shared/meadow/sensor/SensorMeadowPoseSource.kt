package ru.astrainteractive.scenekit.sample.compose.shared.meadow.sensor

import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager
import android.view.Surface
import android.view.View
import kotlinx.coroutines.channels.awaitClose
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.callbackFlow
import kotlinx.coroutines.flow.conflate
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.api.MeadowPoseSource
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPoint
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPose
import kotlin.time.Duration.Companion.nanoseconds

internal class SensorMeadowPoseSource(private val view: View) : MeadowPoseSource {
    private val sensorManager = view.context.getSystemService(SensorManager::class.java)

    override val poses: Flow<MeadowPose> = callbackFlow {
        val listener = object : SensorEventListener {
            override fun onSensorChanged(event: SensorEvent) {
                buildPose(event)?.let(::trySend)
            }

            override fun onAccuracyChanged(sensor: Sensor, accuracy: Int) = Unit
        }
        SENSOR_TYPES
            .mapNotNull { type -> sensorManager.getDefaultSensor(type) }
            .firstOrNull { sensor ->
                sensorManager.registerListener(
                    listener,
                    sensor,
                    SAMPLING_PERIOD_MICROS
                )
            }
        awaitClose { sensorManager.unregisterListener(listener) }
    }.conflate()

    private fun readDeviceAxes(event: SensorEvent, displayRotation: Int): FloatArray? {
        val axes = FloatArray(MATRIX_SIZE)
        if (event.sensor.type != Sensor.TYPE_GRAVITY) {
            SensorManager.getRotationMatrixFromVector(axes, event.values)
            return axes
        }
        val isSideways = displayRotation == Surface.ROTATION_90 || displayRotation == Surface.ROTATION_270
        val reference = if (isSideways) {
            floatArrayOf(
                0f,
                1f,
                0f
            )
        } else {
            floatArrayOf(
                1f,
                0f,
                0f
            )
        }
        val isResolved = SensorManager.getRotationMatrix(
            axes,
            null,
            event.values,
            reference
        )
        return axes.takeIf { isResolved }
    }

    private fun rotateToDisplay(axes: FloatArray, displayRotation: Int): FloatArray {
        val axisX = when (displayRotation) {
            Surface.ROTATION_90 -> SensorManager.AXIS_Y
            Surface.ROTATION_180 -> SensorManager.AXIS_MINUS_X
            Surface.ROTATION_270 -> SensorManager.AXIS_MINUS_Y
            else -> SensorManager.AXIS_X
        }
        val axisY = when (displayRotation) {
            Surface.ROTATION_90 -> SensorManager.AXIS_MINUS_X
            Surface.ROTATION_180 -> SensorManager.AXIS_MINUS_Y
            Surface.ROTATION_270 -> SensorManager.AXIS_X
            else -> SensorManager.AXIS_Y
        }
        val rotated = FloatArray(MATRIX_SIZE)
        SensorManager.remapCoordinateSystem(
            axes,
            axisX,
            axisY,
            rotated
        )
        return rotated
    }

    private fun readColumn(axes: FloatArray, column: Int): MeadowPoint {
        return MeadowPoint(
            x = axes[column],
            y = axes[column + ROW_SIZE],
            z = axes[column + 2 * ROW_SIZE]
        )
    }

    private fun buildPose(event: SensorEvent): MeadowPose? {
        val displayRotation = view.display?.rotation ?: Surface.ROTATION_0
        val deviceAxes = readDeviceAxes(event, displayRotation) ?: return null
        val axes = rotateToDisplay(deviceAxes, displayRotation)
        return MeadowPose(
            right = readColumn(axes, 0),
            up = readColumn(axes, 1),
            normal = readColumn(axes, 2),
            timestamp = event.timestamp.nanoseconds
        )
    }

    private companion object {
        const val ROW_SIZE = 3
        const val MATRIX_SIZE = 9
        const val SAMPLING_PERIOD_MICROS = 33_333
        val SENSOR_TYPES = listOf(Sensor.TYPE_GAME_ROTATION_VECTOR, Sensor.TYPE_GRAVITY)
    }
}

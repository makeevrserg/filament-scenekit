package ru.astrainteractive.scenekit.core.geometry.model

public class ViewCamera(
    public val model: FloatArray,
    public val projection: DoubleArray,
    public val near: Double,
    public val far: Double,
) {
    init {
        require(model.size == MATRIX_SIZE && projection.size == MATRIX_SIZE) {
            "a camera needs two matrices of $MATRIX_SIZE numbers, not ${model.size} and ${projection.size}"
        }
    }

    private companion object {
        const val MATRIX_SIZE = 16
    }
}

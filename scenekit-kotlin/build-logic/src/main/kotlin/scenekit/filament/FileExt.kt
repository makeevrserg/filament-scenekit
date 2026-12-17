package scenekit.filament

import java.io.File
import java.io.OutputStream
import java.security.DigestInputStream
import java.security.MessageDigest

internal fun File.computeSha256(): String {
    val digest = MessageDigest.getInstance("SHA-256")
    DigestInputStream(inputStream().buffered(), digest).use { input ->
        input.copyTo(OutputStream.nullOutputStream())
    }
    return digest.digest().joinToString("") { byte -> "%02x".format(byte) }
}

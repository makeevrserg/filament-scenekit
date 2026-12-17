@file:Suppress("FunctionNaming")

package uniffi.sk_ffi

import kotlin.test.Test
import kotlin.test.assertFailsWith

class SkCoreTest {
    @Test
    fun GIVEN_manifest_bytes_not_json_WHEN_sk_core_is_loaded_THEN_invalid_json_exception_is_thrown() {
        assertFailsWith<SkException.InvalidJson> {
            SkCore.loadBytes("not json".encodeToByteArray(), moduleColors = false)
        }
    }
}

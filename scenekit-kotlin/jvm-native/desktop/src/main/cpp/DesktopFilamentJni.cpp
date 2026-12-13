#include <jni.h>

#include <filament/Engine.h>
#include <filament/IndirectLight.h>
#include <filament/Skybox.h>
#include <ktxreader/Ktx1Reader.h>
#include <private/backend/VirtualMachineEnv.h>

#include "common/NioUtils.h"

using namespace filament;
using namespace ktxreader;

static jlong nCreateKTXTexture(JNIEnv* env, jclass,
        jlong nativeEngine, jobject javaBuffer, jint remaining, jboolean srgb) {
    Engine* engine = reinterpret_cast<Engine*>(nativeEngine);
    AutoBuffer buffer(env, javaBuffer, remaining);
    Ktx1Bundle* bundle = new Ktx1Bundle(
            static_cast<const uint8_t*>(buffer.getData()),
            static_cast<uint32_t>(buffer.getSize()));
    return reinterpret_cast<jlong>(Ktx1Reader::createTexture(
            engine,
            *bundle,
            srgb == JNI_TRUE,
            [](void* userdata) {
                delete static_cast<Ktx1Bundle*>(userdata);
            },
            bundle));
}

static jlong nCreateIndirectLight(JNIEnv* env, jclass,
        jlong nativeEngine, jlong ktxTexture, jfloatArray sphericalHarmonics) {
    Engine* engine = reinterpret_cast<Engine*>(nativeEngine);
    Texture* cubemap = reinterpret_cast<Texture*>(ktxTexture);
    jfloat* harmonics = env->GetFloatArrayElements(sphericalHarmonics, nullptr);
    IndirectLight* indirectLight = IndirectLight::Builder()
            .reflections(cubemap)
            .irradiance(3, reinterpret_cast<filament::math::float3*>(harmonics))
            .intensity(30000.0f)
            .build(*engine);
    env->ReleaseFloatArrayElements(sphericalHarmonics, harmonics, JNI_ABORT);
    return reinterpret_cast<jlong>(indirectLight);
}

static jlong nCreateSkybox(JNIEnv*, jclass, jlong nativeEngine, jlong ktxTexture) {
    Engine* engine = reinterpret_cast<Engine*>(nativeEngine);
    Texture* cubemap = reinterpret_cast<Texture*>(ktxTexture);
    return reinterpret_cast<jlong>(Skybox::Builder().environment(cubemap).showSun(true).build(*engine));
}

static jboolean nGetSphericalHarmonics(JNIEnv* env, jclass,
        jobject javaBuffer, jint remaining, jfloatArray outSphericalHarmonics_) {
    AutoBuffer buffer(env, javaBuffer, remaining);
    Ktx1Bundle bundle(
            static_cast<const uint8_t*>(buffer.getData()),
            static_cast<uint32_t>(buffer.getSize()));
    jfloat* outSphericalHarmonics = env->GetFloatArrayElements(outSphericalHarmonics_, nullptr);
    const bool success = bundle.getSphericalHarmonics(
            reinterpret_cast<filament::math::float3*>(outSphericalHarmonics));
    env->ReleaseFloatArrayElements(outSphericalHarmonics_, outSphericalHarmonics, 0);
    return success ? JNI_TRUE : JNI_FALSE;
}

extern "C" JNIEXPORT jint JNICALL JNI_OnLoad(JavaVM* vm, void*) {
    JNIEnv* env = nullptr;
    if (vm->GetEnv(reinterpret_cast<void**>(&env), JNI_VERSION_1_6) != JNI_OK) {
        return JNI_ERR;
    }

    ::filament::VirtualMachineEnv::JNI_OnLoad(vm);

    jclass ktxLoaderClass = env->FindClass("com/google/android/filament/utils/KTX1Loader");
    if (ktxLoaderClass != nullptr) {
        static const JNINativeMethod ktxMethods[] = {
            {
                const_cast<char*>("nCreateKTXTexture"),
                const_cast<char*>("(JLjava/nio/Buffer;IZ)J"),
                reinterpret_cast<void*>(nCreateKTXTexture)
            },
            {
                const_cast<char*>("nCreateIndirectLight"),
                const_cast<char*>("(JJ[F)J"),
                reinterpret_cast<void*>(nCreateIndirectLight)
            },
            {
                const_cast<char*>("nCreateSkybox"),
                const_cast<char*>("(JJ)J"),
                reinterpret_cast<void*>(nCreateSkybox)
            },
            {
                const_cast<char*>("nGetSphericalHarmonics"),
                const_cast<char*>("(Ljava/nio/Buffer;I[F)Z"),
                reinterpret_cast<void*>(nGetSphericalHarmonics)
            },
        };
        const jint rc = env->RegisterNatives(
                ktxLoaderClass,
                ktxMethods,
                static_cast<jint>(sizeof(ktxMethods) / sizeof(JNINativeMethod)));
        if (rc != JNI_OK) {
            return rc;
        }
    } else {
        env->ExceptionClear();
    }

    return JNI_VERSION_1_6;
}

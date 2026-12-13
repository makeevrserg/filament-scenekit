#include <jni.h>
#include <cstdint>

extern "C" {

void* getNativeWindow(JNIEnv* env, jclass, jobject surface) {
    if (surface == nullptr) {
        return nullptr;
    }
    jclass longClass = env->FindClass("java/lang/Long");
    if (longClass != nullptr && env->IsInstanceOf(surface, longClass)) {
        jmethodID longValue = env->GetMethodID(longClass, "longValue", "()J");
        return reinterpret_cast<void*>(static_cast<intptr_t>(env->CallLongMethod(surface, longValue)));
    }
    return nullptr;
}

void releaseNativeWindow(void*) {
}

jlong createNativeSurface(jint, jint) {
    return 0;
}

void destroyNativeSurface(jlong) {
}

}

package com.google.android.filament;

class DesktopPlatform extends Platform {
    @Override
    void log(String message) {
        System.out.println(message);
    }

    @Override
    void warn(String message) {
        System.err.println(message);
    }

    @Override
    boolean validateStreamSource(Object object) {
        return false;
    }

    @Override
    boolean validateSurface(Object object) {
        return object instanceof Long || object instanceof NativeSurface;
    }

    @Override
    boolean validateSharedContext(Object object) {
        return object instanceof Long;
    }

    @Override
    long getSharedContextNativeHandle(Object sharedContext) {
        if (sharedContext instanceof Long) {
            return (Long) sharedContext;
        }
        return 0L;
    }
}

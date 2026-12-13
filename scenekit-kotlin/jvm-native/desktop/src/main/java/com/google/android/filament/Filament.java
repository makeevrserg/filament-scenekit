package com.google.android.filament;

import com.flipperdevices.scenekit.jvm.FilamentDesktopLoader;

public final class Filament {
    static {
        Platform.get();
        FilamentDesktopLoader.load();
    }

    private Filament() {
    }

    public static void init() {
        FilamentDesktopLoader.load();
    }
}

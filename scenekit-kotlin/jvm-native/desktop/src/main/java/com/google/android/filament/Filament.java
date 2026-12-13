package com.google.android.filament;

import ru.astrainteractive.scenekit.jvm.FilamentDesktopLoader;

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

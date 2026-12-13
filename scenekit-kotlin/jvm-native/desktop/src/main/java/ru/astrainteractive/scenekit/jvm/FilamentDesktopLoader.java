/*
 * Adapted from Filament KMP (https://github.com/Erkko68/filament-kmp),
 * desktop/src/main/java/io/github/erkko68/filament/desktop/FilamentLoader.java,
 * licensed under the Apache License, Version 2.0.
 * Modified for scenekit-jvm-native (library name, properties, cache directory).
 */
package ru.astrainteractive.scenekit.jvm;

import java.io.File;
import java.io.FileNotFoundException;
import java.io.IOException;
import java.io.InputStream;
import java.io.RandomAccessFile;
import java.nio.channels.FileLock;
import java.nio.file.AtomicMoveNotSupportedException;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;
import java.security.MessageDigest;
import java.util.concurrent.TimeUnit;
import java.util.function.Supplier;

public final class FilamentDesktopLoader {

    private static final String LIB_NAME = "filament-desktop-jni";
    private static final Object EXTRACT_LOCK = new Object();
    private static volatile boolean sLoaded = false;

    private FilamentDesktopLoader() {
    }

    public static synchronized void load() {
        if (sLoaded) {
            return;
        }
        try {
            findAndLoad();
            sLoaded = true;
        } catch (Throwable e) {
            throw new RuntimeException("Failed to load native library '" + LIB_NAME + "': " + e, e);
        }
    }

    private static void findAndLoad() throws Exception {
        String libFileName = platformLibFileName();

        String libraryPath = System.getProperty("scenekit.filament.library.path");
        if (libraryPath != null) {
            loadOrCopy(new File(libraryPath, libFileName));
            return;
        }

        UnsatisfiedLinkError notShipped;
        try {
            System.loadLibrary(LIB_NAME);
            return;
        } catch (UnsatisfiedLinkError e) {
            notShipped = e;
        }

        String resourcePath = "/natives/" + platformArch() + "/" + libFileName;
        if (FilamentDesktopLoader.class.getResource(resourcePath) == null) {
            throw new FileNotFoundException(
                    "Native library not found in resources: "
                            + resourcePath
                            + " (and loadLibrary failed: "
                            + notShipped.getMessage()
                            + ")"
            );
        }

        File cacheRoot = new File(System.getProperty(
                "scenekit.filament.data.path",
                System.getProperty("user.home") + File.separator + ".scenekit-filament"
        ));
        String hash = resourceHash(resourcePath);
        File libDir = new File(cacheRoot, LIB_NAME + "-" + hash);
        File lib = extractIfNeeded(cacheRoot, libDir, libFileName, () -> resourceStream(resourcePath));
        libDir.setLastModified(System.currentTimeMillis());
        loadOrCopy(lib);
        cleanupStaleCaches(cacheRoot, libDir);
    }

    private static String platformArch() {
        String os = System.getProperty("os.name").toLowerCase();
        String arch = System.getProperty("os.arch").toLowerCase();
        String platform;
        if (os.contains("win")) {
            platform = "windows";
        } else if (os.contains("mac") || os.contains("darwin")) {
            platform = "macos";
        } else if (os.contains("nux") || os.contains("nix") || os.contains("aix")) {
            platform = "linux";
        } else {
            throw new UnsupportedOperationException("Unsupported OS: " + os);
        }
        String archDir = (arch.contains("aarch64") || arch.contains("arm64")) ? "arm64" : "x64";
        return platform + "-" + archDir;
    }

    private static String platformLibFileName() {
        String os = System.getProperty("os.name").toLowerCase();
        if (os.contains("win")) {
            return LIB_NAME + ".dll";
        }
        if (os.contains("mac") || os.contains("darwin")) {
            return "lib" + LIB_NAME + ".dylib";
        }
        return "lib" + LIB_NAME + ".so";
    }

    private static InputStream resourceStream(String resourcePath) {
        InputStream is = FilamentDesktopLoader.class.getResourceAsStream(resourcePath);
        if (is == null) {
            throw new IllegalStateException("Resource vanished: " + resourcePath);
        }
        return is;
    }

    private static String resourceHash(String resourcePath) throws Exception {
        try (InputStream stamp = FilamentDesktopLoader.class.getResourceAsStream(resourcePath + ".sha256")) {
            if (stamp != null) {
                return new String(stamp.readAllBytes()).trim().substring(0, 16);
            }
        }
        MessageDigest md = MessageDigest.getInstance("SHA-256");
        try (InputStream is = resourceStream(resourcePath)) {
            byte[] buf = new byte[64 * 1024];
            int n;
            while ((n = is.read(buf)) >= 0) {
                md.update(buf, 0, n);
            }
        }
        StringBuilder hex = new StringBuilder();
        for (byte b : md.digest()) {
            hex.append(String.format("%02x", b));
        }
        return hex.substring(0, 16);
    }

    static File extractIfNeeded(
            File cacheRoot,
            File libDir,
            String libFileName,
            Supplier<InputStream> content
    ) throws IOException {
        File lib = new File(libDir, libFileName);
        if (lib.isFile()) {
            return lib;
        }
        if (!libDir.isDirectory() && !libDir.mkdirs() && !libDir.isDirectory()) {
            throw new IOException("Cannot create cache dir: " + libDir);
        }
        File lockFile = new File(cacheRoot, ".lock");
        synchronized (EXTRACT_LOCK) {
            try (RandomAccessFile raf = new RandomAccessFile(lockFile, "rw");
                 FileLock ignored = raf.getChannel().lock()) {
                if (lib.isFile()) {
                    return lib;
                }
                File tmp = File.createTempFile(LIB_NAME, ".tmp", libDir);
                try (InputStream is = content.get()) {
                    Files.copy(is, tmp.toPath(), StandardCopyOption.REPLACE_EXISTING);
                }
                try {
                    Files.move(tmp.toPath(), lib.toPath(),
                            StandardCopyOption.ATOMIC_MOVE, StandardCopyOption.REPLACE_EXISTING);
                } catch (AtomicMoveNotSupportedException e) {
                    Files.move(tmp.toPath(), lib.toPath(), StandardCopyOption.REPLACE_EXISTING);
                }
            }
        }
        return lib;
    }

    private static void loadOrCopy(File lib) throws IOException {
        try {
            System.load(lib.getAbsolutePath());
        } catch (UnsatisfiedLinkError e) {
            String msg = e.getMessage();
            if (msg == null || !msg.contains("already loaded in another classloader")) {
                throw e;
            }
            File copyDir = Files.createTempDirectory("scenekit-filament").toFile();
            File copy = new File(copyDir, lib.getName());
            Files.copy(lib.toPath(), copy.toPath(), StandardCopyOption.REPLACE_EXISTING);
            copy.deleteOnExit();
            copyDir.deleteOnExit();
            System.load(copy.getAbsolutePath());
        }
    }

    static void cleanupStaleCaches(File cacheRoot, File currentLibDir) {
        int days = Integer.getInteger("scenekit.filament.data.cleanup.days", 30);
        if (days <= 0) {
            return;
        }
        long cutoff = System.currentTimeMillis() - TimeUnit.DAYS.toMillis(days);
        File[] dirs = cacheRoot.listFiles(file ->
                file.isDirectory() && file.getName().startsWith(LIB_NAME + "-") && !file.equals(currentLibDir));
        if (dirs == null) {
            return;
        }
        for (File dir : dirs) {
            if (dir.lastModified() >= cutoff) {
                continue;
            }
            File[] files = dir.listFiles();
            if (files != null) {
                for (File f : files) {
                    f.delete();
                }
            }
            dir.delete();
        }
    }
}

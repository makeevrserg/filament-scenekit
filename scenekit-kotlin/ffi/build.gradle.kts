import dev.oxikt.gradle.plugin.model.RustHost

plugins {
    alias(libs.plugins.kotlin.multiplatform)
    alias(libs.plugins.android.kmp.library)
    alias(libs.plugins.wire)
    alias(libs.plugins.oxikt)
    id("scenekit-kmp-library")
}

val rustDirectory = layout.projectDirectory.dir("../" + property("scenekit.rust.dir").toString())
val isAndroidOnly = providers
    .gradleProperty("scenekit.androidOnly")
    .map(String::toBoolean)
    .getOrElse(false)

uniffi {
    bindgenFromGitTag("https://github.com/UbiqueInnovation/oxikt.git", "v" + libs.versions.oxikt.runtime.get())
    addRuntime = false
    generateFromLibrary {
        packageName = "uniffi.sk_ffi"
    }
}

cargo {
    packageDirectory = rustDirectory.dir("sk-ffi")
    ndkVersion = property("scenekit.ndk.version").toString()
    androidDebugAbis.add("arm64-v8a")
}

wire {
    sourcePath {
        srcDir(rustDirectory.dir("proto"))
    }
    kotlin {}
}

kotlin {
    android {
        optimization {
            consumerKeepRules.publish = true
            consumerKeepRules.files.add(project.file("consumer-rules.pro"))
        }
    }

    if (RustHost.Platform.MacOS.isCurrent && !isAndroidOnly) {
        iosArm64()
        iosSimulatorArm64()
        macosArm64()
    }

    sourceSets {
        commonMain.dependencies {
            api(libs.wire.runtime)
            implementation(libs.oxikt.runtime)
        }

        commonTest.dependencies {
            implementation(libs.kotlin.test)
        }
    }
}

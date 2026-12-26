# SceneKit

SceneKit plays animated 3D scenes on Android, iOS and desktop. Designers author scenes in Godot. A Rust core evaluates them. Kotlin and Swift render them with Filament.

This file is the entry point for agents and people who work on this repository. Read it before you change anything. Code facts were checked against the code at commit `af66066`. Measured numbers come from the working notes in `.ignore/` (handoffs and verify reports); they are marked as such. Plans that are not implemented are marked **Plan**.

Repository: `github.com/makeevrserg/filament-scenekit`. Commands below run from the repository root unless they `cd` first.

## Contents

1. [What it is](#1-what-it-is)
2. [Repository layout](#2-repository-layout)
3. [Prerequisites and builds](#3-prerequisites-and-builds)
4. [Godot plugin and scene export](#4-godot-plugin-and-scene-export)
5. [Using the Kotlin library](#5-using-the-kotlin-library)
6. [Swift renderer on iOS and macOS](#6-swift-renderer-on-ios-and-macos)
7. [Performance rules](#7-performance-rules)
8. [Verifying on a device](#8-verifying-on-a-device)
9. [Conventions for agents](#9-conventions-for-agents)

## 1. What it is

The pipeline has three stages.

1. **Authoring.** Godot 4.7 with the SceneKit addon. The designer builds the scene from data nodes (`SKScene`, `SKCloner`, `SKEffector`, `SKField`, `SKLSystem`, `SKDeformer`, materials, state layers, bindings). The addon holds no evaluation logic. Its preview runs the Rust core through the `SKCore` GDExtension class.
2. **Export.** The exporter writes a scene folder: `manifest.json` (a manifest in the SceneKit v8 schema, `MANIFEST_VERSION := 8` in the exporter), images and meshes. Then it runs `sk-matgen` (Filament materials) and `sk-pack` (compact runtime assets).
3. **Runtime.** The Kotlin library loads the folder. The Rust core (`sk-core`, through `sk-ffi` and UniFFI) evaluates the scene every frame: timelines, state machine, bindings graph, cloners, effectors, fields, curl and noise, deformers and L-systems. Kotlin only uploads the results to Filament and draws.

```mermaid
flowchart LR
  subgraph Godot["Godot 4.7 project"]
    A[addons/scenekit GDScript nodes] -->|preview| G[SKCore GDExtension<br/>sk-godot]
    A -->|export| E[sk_exporter.gd]
  end
  E --> M[manifest.json + assets]
  M --> MG[sk-matgen<br/>.mat + .params.json + .filamat]
  M --> PK[sk-pack<br/>packed/]
  subgraph App["App process"]
    F[SceneFolder okio] --> RT[SceneKitRuntime<br/>one Filament Engine, one render lane]
    RT --> SC[SceneKitScene]
    SC -->|OxiKT UniFFI over JNA| FFI[sk-ffi SkCore<br/>sk-api Session<br/>sk-core Scene]
    SC --> R[SceneRenderer<br/>Filament]
    R --> V[SceneKitSceneView<br/>TextureView / SurfaceView / desktop Canvas]
  end
  MG --> F
  PK --> F
  G -.same core.- FFI
```

### Data flow

- **Load once.** `SkCore.loadBytes(manifest, moduleColors)` parses the manifest. `SkCore.description()` returns one protobuf `SceneDescription` (`core/proto/sceneapi/v1/scene_description.proto`): nodes, datablocks, lights, cameras, view, environment, bindings, texture URIs, L-systems, property pointers, baked file URIs. Kotlin decodes it once.
- **Per frame.** `SkCore.tick(dt)` returns a `FrameView`: the address and length of an encoded `Frame` message and of a data block, plus `revision` and `changed`. Both buffers live in Rust. Kotlin reads them in place (zero copy) after `tick` returns; they stay valid until the next call on that `SkCore`.
- **Revisions.** `Frame.revision` increases by one per published frame. `Frame.changed_nodes` lists the nodes whose world matrix changed. `ModuleFrame.revision`, `LSystemFrame.pulses_revision`, `DeformerState.revision` and `MotionFrame.table_revision` tell Kotlin which uploads to skip. When `changed` is false and the revision is continuous, Kotlin skips decode and apply for that frame.
- **Commands.** Bindings, triggers, reset and `SetMotion` go in as encoded `Command` messages (`core/proto/sceneapi/v1/scene_api.proto`).
- **Threading.** All Filament and core calls of every scene run on one thread, the render lane `scenekit-render` owned by `SceneKitRuntime`. On Android the frame clock also runs on that thread (its own `Choreographer`), so a main-thread stall does not stop rendering.

## 2. Repository layout

Tracked in git:

| Path | What it is |
|---|---|
| `core/Cargo.toml` | Rust workspace, edition 2024. Lints deny `unsafe_code`, `unwrap_used`, `expect_used`, `panic`. |
| `core/rust-toolchain.toml` | Pins Rust 1.99.0. |
| `core/proto/sceneapi/v1/` | `scene_api.proto` (Command, Frame) and `scene_description.proto` (SceneDescription). Shared by Rust (prost via protox, no protoc) and Kotlin (Wire). |
| `core/sk-core` | Scene evaluation: manifest model, timelines, state machine, bindings graph, cloners, effectors, fields, curl, noise, deformers, L-system, GPU motion eligibility. Bins `sk-bench`, `sk-probe`. |
| `core/sk-api` | `Session` (load, tick, commands, reset) and the frame `Publisher` (revisions, changed-only data). Bin `sk-frame-bench`. |
| `core/sk-ffi` | UniFFI 0.32 API (pinned `=0.32.0`, the version OxiKT 1.5.0 supports) for Kotlin and Swift: `SkCore`, `sphere_mesh`, `plane_mesh`. `cdylib` + `staticlib` + `lib`. Bin `uniffi-bindgen` (Swift bindings). |
| `core/sk-godot` | gdext 0.5.6 (`api-4-7`) GDExtension, class `SKCore` for the editor preview. |
| `core/sk-matgen` | Generates Filament `.mat` sources and `.params.json` from the manifest material graphs; optionally compiles them with `matc`. GLSL snippets in `src/glsl/`. |
| `core/sk-pack` | Packs an exported folder into `packed/`: compact manifest, ASTC and RGBA8 KTX2 textures, baked `.skmesh` meshes, trimmed params. Verifies that the packed scene evaluates identically. |
| `scenekit-godot/addons/scenekit` | The Godot addon: `data/` (`SK*` nodes and resources), `export/` (`sk_exporter.gd`, `sk_timelines.gd`), `bin/` (`scenekit.gdextension`; the built library and tools go into the ignored `bin/<os>/`). The editor plugin, inspector, export dialog, preview, preview HUD and the command-line export are native classes of `core/sk-godot` (`SKPlugin`, `SKInspector`, `SKExportDialog`, `SKPreview`, `SKPreviewHud`, `SKExportCli`); the addon has no `plugin.cfg` and no scripts of its own for them. Godot projects install it from the release zip or link it in (section 4). |
| `scenekit-kotlin/` | Kotlin Multiplatform library, targets Android and JVM desktop; `:scenekit-ffi` also targets iOS and macOS on a macOS host. Gradle 9.7, Kotlin 2.5.0, AGP 9.2.1, Compose Multiplatform 1.12.1. |
| `scenekit-kotlin/ffi` | Gradle unit `:scenekit-ffi`: the OxiKT Gradle plugin builds `sk-ffi` (JVM host, Android arm64-v8a, and on macOS iosArm64, iosSimulatorArm64, macosArm64) and generates the Kotlin Multiplatform bindings; Wire generates classes from `core/proto`. |
| `scenekit-kotlin/core` | Gradle unit `:scenekit-core`: runtime, scene, Filament renderer, render settings, frame statistics. No Compose. |
| `scenekit-kotlin/compose` | Gradle unit `:scenekit-compose`: `SceneKitSceneView` and `SceneCapture.toImageBitmap()`. |
| `scenekit-kotlin/godot` | Gradle unit `:scenekit-godot`: the renderer of the Godot addon, called through JNI, and the task `stageRenderer` that collects it with a trimmed Java runtime (section 4). Not published. |
| `sample/godot` | Sample Godot project: the woolgathering meadow with sheep. It links the addon from `scenekit-godot/` (section 4, Sample project). |
| `sample/compose` | Compose Multiplatform sample app for the woolgathering meadow on Android and desktop JVM: Gradle units `:sample:compose:shared`, `:sample:compose:android` and `:sample:compose:desktop` of the `scenekit-kotlin/` build (section 4, Compose sample). |
| `scenekit-tride-converter/` | Standalone Rust CLI that converts Tride manifests (`tride_*` material nodes and `trideRuntimeVersion`) into SceneKit manifests for the iOS comparison benchmark. |
| `tools/build_godot_extension.sh` | Builds `sk-godot` for the host into `scenekit-godot/addons/scenekit/bin/<os>/`, and with `--with-renderer` the Filament renderer of the addon (section 4). |
| `tools/build_scene.sh` | Legacy path: builds a scene folder from a reference SceneKit manifest under `.ignore/reference/` with sk-matgen. It does not run sk-pack. Not used for Godot exports. |

Not tracked (see `.gitignore`):

| Path | What it is |
|---|---|
| `tools/filament/` | Filament host tools: `bin/matc`, `bin/basisu` (Basis Universal 2.10.0) and others. A fresh clone does not have them. Supply them yourself; sk-matgen and sk-pack look for them in `tools/filament/bin/` of the checkout they were built from unless you pass `--matc` or `--basisu`. Use a `matc` from the same Filament release as the runtime (`1.83.0-fork2.3` of `busy-app/filament`): a `.filamat` compiled by another release does not load. |
| `build/scenes/` | Exported scene folders (`godot_<scene>` from Godot, `<scene>` from the legacy script). Consumers read from here. |
| `core/target/` | Cargo output. |
| `scenekit-godot/addons/scenekit/bin/<os>/` | The built GDExtension library loaded by the Godot editor, and optionally the Filament tools copied by `--with-tools` and the Filament renderer built by `--with-renderer` (section 4). |
| `.ignore/` | Working notes, handoffs, reports, benchmarks (`.ignore/kbench`), probes. Not part of the product. |
| `*.md` | Every Markdown file is ignored, including this one. See section 9. |

Outside this repository:

- **The Godot project with the other scenes** (`sample-animation-busy`) is not a git repository and its location differs per machine. It links the addon from `scenekit-godot/` (section 4). (`.ignore/addon/` is an old, unrelated Python addon.)
- **Filament** is the fork `busy-app/filament`, version `1.83.0-fork2.3`. Android takes `ru.astrainteractive.filament:filament-android` and `filament-utils-android` from the Maven repository `https://reposilite.astrainteractive.ru/releases`, not from Maven Central. The desktop JNI library, the XCFramework and the bundled `matc` and `basisu` are made from the archives of its GitHub releases. The fork adds `Engine.Builder.blobCache`, `Engine.destroySwapChainKeepingWindow` with `NativeWindowReference`, and the feature flag `backend.vulkan.enable_pipeline_cache_persistence`. Do not assume upstream Filament has them. An Android app cannot also use TrideKit: its `ws.tride.filament` artifacts hold the same classes.

## 3. Prerequisites and builds

### Tools

| Tool | Version | Used for |
|---|---|---|
| Rust | 1.99.0 (pinned by `core/rust-toolchain.toml`) | all crates |
| OxiKT Gradle plugin | 1.5.0 (Gradle Plugin Portal) | Kotlin `sk-ffi` bindings and Rust builds |
| Rust targets `aarch64-linux-android`, `aarch64-apple-darwin`, `aarch64-apple-ios`, `aarch64-apple-ios-sim` | - | Android and Apple `sk-ffi`; the OxiKT plugin runs `rustup target add` for a missing one |
| Android NDK | 26.1.10909125 (`scenekit.ndk.version` in `scenekit-kotlin/gradle.properties`) | Android `sk-ffi` |
| Xcode command line tools | - | Apple `sk-ffi` targets, macOS hosts only |
| Android SDK | compileSdk 37, minSdk 26 | Kotlin library |
| JDK | 21 (kbench uses `jvmToolchain(21)`); 25 for the renderer of the Godot addon, which carries a runtime cut from it | Gradle |
| Godot | 4.7.2 (`compatibility_minimum = 4.7`) | authoring, export |
| Filament `matc`, `basisu` | see section 2 | materials, ASTC |

`scenekit-kotlin/local.properties` must contain `sdk.dir`. It is gitignored.

### Rust

```sh
cd core
cargo check --workspace --all-targets
cargo build --release -p sk-matgen -p sk-pack          # exporter tools -> core/target/release/
cargo build --release -p sk-api --bin sk-frame-bench    # core benchmark
```

Do not run `tools/build_godot_extension.sh` while a Godot editor has the extension loaded. See section 4.

### Kotlin library

```sh
cd scenekit-kotlin
./gradlew :scenekit-core:compileKotlinJvm :scenekit-core:compileAndroidMain           :scenekit-compose:compileKotlinJvm :scenekit-compose:compileAndroidMain
./gradlew publishToMavenLocal
```

What the ffi unit does (`scenekit-kotlin/ffi/build.gradle.kts`):

- The OxiKT Gradle plugin (`dev.oxikt.gradle.plugin`, `uniffi { }` and `cargo { }` blocks) builds `core/sk-ffi` (from `scenekit.rust.dir`) once per Rust target and generates the bindings in package `uniffi.sk_ffi` into `ffi/build/uniffi/bindings/` (`commonMain`, `jvmMain`, `androidMain`, `nativeMain`). It installs its generator `uniffi-bindgen-kotlin-multiplatform` with `cargo install` from the OxiKT Git tag `v1.5.0` on first use; the runtime `dev.oxikt:runtime` 1.5.0 comes from Maven Central. Its Cargo tasks are named `cargoBuild<RustTarget><Debug|Release>`, the suffix following `-PreleaseBuild`, not the profile. In the default workspace mode each runs `cargo build --lib --target <triple> --package sk-ffi` from the workspace root `core/`, so on an Apple silicon host the JVM library, the bindings and `macosArm64` share `cargoBuildAarch64AppleDarwinDebug`.
- OxiKT 1.5.0 runs Cargo with the dev profile unless `-PreleaseBuild=true` is set, and has no option to choose the profile. `[profile.dev]` in `core/Cargo.toml` therefore has the settings of `[profile.release]` (`opt-level = 3`, no debug info, debug assertions or overflow checks, no incremental build, `lto = "thin"`, `codegen-units = 1`), so these builds compile the same code as `--release`. This holds for every `cargo build` in the workspace; `[profile.test]` keeps `cargo test` unoptimized and checked.
- Without `-PreleaseBuild=true` JVM gets the build host's library under its JNA resource prefix (for example `darwin-aarch64`), Android gets `arm64-v8a` only (`androidDebugAbis`). With `-PreleaseBuild=true` Cargo builds for macOS and Linux (`aarch64`, `x86_64`) and Windows `x86_64` on JVM and for `arm64-v8a`, `armeabi-v7a`, `x86_64` on Android, which needs a cross toolchain per foreign desktop target.
- On a macOS host the unit also has the Kotlin/Native targets `iosArm64`, `iosSimulatorArm64` and `macosArm64`, which link `libsk_ffi.a` through cinterop.
- Wire generates the protobuf classes from `core/proto` into `commonMain`.

Published coordinates (group `ru.astrainteractive.scenekit` from `klibs.publish.groupId`, version `0.9.0` from `klibs.project.version.string` in `scenekit-kotlin/gradle.properties`), in `~/.m2/repository/ru/astrainteractive/scenekit/` after `publishToMavenLocal`, and on Maven Central after a release (see Releases below):

- `scenekit-ffi`, `scenekit-core`, `scenekit-compose` (KMP root) and their `-android` and `-jvm` variants.
- `scenekit-ffi-iosarm64`, `scenekit-ffi-iossimulatorarm64` and `scenekit-ffi-macosarm64`, published only from a macOS host.

A consumer must declare `mavenLocal()` and must republish after every library or Rust change. A stale mavenLocal copy is the most common reason a fix "does not work" in the consumer.

### Swift lint

Pull requests targeting `master` run strict linting with SwiftLint 0.65.1 (`.github/workflows/call-run-swiftlint.yml`). To run the same check locally, use `cd scenekit-swift && swiftlint lint`.

Once the Swift package's build dependencies are available, run `./scenekit-swift/lint.sh` from the repository root to also run compiler-based analysis on a clean macOS build that includes the test targets.

### Releases

CI lives in `.github/workflows`: `call-*.yml` are reusable workflows, `validate-pull-request.yml` and `release-master.yml` call them.

- **One version.** `klibs.project.version.string` in `scenekit-kotlin/gradle.properties` is the version of every product: the Kotlin artifacts, the Godot addon and the Swift package. The GitHub release tag is that version without a prefix.
- **Pull requests into `master`** run `Validate Pull Request`: the Gradle wrapper checksum, a check that the version differs from the one on `master`, SwiftLint, the Godot addon build, the XCFramework build and `./gradlew assemble` of `scenekit-kotlin`. Bump the version in every pull request, because every push to `master` releases it.
- **Every push to `master`** runs `Release Master`. It builds the Godot addon zip, the XCFrameworks and the Filament JNI library for Linux x64, Linux arm64 and Windows x64. Then it publishes `scenekit-kotlin` to Maven Central from a macOS runner with `-PreleaseBuild=true` and `-PfilamentArtifactsDir` (OxiKT cross-compiles `sk-ffi` for every desktop and Android target there). Last, it creates the GitHub release with `scenekit-godot-addon.zip`, `scenekit-swift.zip` (the Swift package with its generated `sk_ffi.swift` and `Proto/` and both XCFrameworks), `SkFFI.xcframework.zip` and `Filament.xcframework.zip`. Maven Central cannot take a version back, so the publication waits for every other product to build.
- **Secrets.** The Maven Central publication needs the repository secrets `ORG_GRADLE_PROJECT_MAVENCENTRALUSERNAME`, `ORG_GRADLE_PROJECT_MAVENCENTRALPASSWORD`, `ORG_GRADLE_PROJECT_SIGNINGINMEMORYKEY`, `ORG_GRADLE_PROJECT_SIGNINGINMEMORYKEYID` and `ORG_GRADLE_PROJECT_SIGNINGINMEMORYKEYPASSWORD`. `ACTIONS_TOKEN` is optional; without it the release is created with the workflow token.

## 4. Godot plugin and scene export

### Install into a Godot project

The addon targets the Godot 4.7 desktop editor. The release zip carries the library for macOS (one universal library for Apple silicon and Intel), Linux x86_64 and Windows x86_64. The Linux and Windows libraries are built by CI and are untested on those systems.

**From a release (users).**

1. Download `scenekit-godot-addon.zip` from the GitHub release of the version you want (section 3, Releases). Every pull request run of `Validate Pull Request` also keeps it inside the run artifact `release-godot-addon`.
2. Unzip it into the root of your Godot project. The zip root is `addons/`, so you get `<project>/addons/scenekit/`.
3. macOS only: the library and the tools are not signed with a Developer ID and not notarized. If the zip was downloaded with a browser, remove the quarantine flag before opening the project: `xattr -dr com.apple.quarantine <project>/addons/scenekit`.
4. Open the project. The SceneKit editor plugin is registered by the native extension itself, so there is nothing to enable in Project Settings > Plugins. Restart the editor once after the first install.
5. The preview and the scene export work from the zip alone. The export runs the material compiler and the packer inside the native library and uses the `matc` and `basisu` bundled in `bin/<os>/tools/`; it needs no checkout and no `SCENEKIT_ROOT`. On macOS the export supports Apple silicon only, because the bundled tools are arm64 binaries. Export on Linux and Windows is untested.

**From a checkout (developers).**

1. Symlink the addon into the project: `ln -s <checkout>/scenekit-godot/addons/scenekit <project>/addons/scenekit`.
2. Build the library for your host, with no editor running that project: `tools/build_godot_extension.sh`. It runs `cargo build --release -p sk-godot` in `core/` and installs the result into `scenekit-godot/addons/scenekit/bin/<os>/`. On macOS it builds a universal library when the rustup targets `aarch64-apple-darwin` and `x86_64-apple-darwin` are both installed, else only the host architecture. Options: `--locked` passes `--locked` to Cargo; `--with-tools` also copies `matc` and `basisu` from `tools/filament/bin/` (or from `$FILAMENT_BIN`) into `bin/<os>/tools/`, and fails before building when either is missing or not executable; `--with-renderer` also builds the Filament renderer with the Gradle task `:scenekit-godot:stageRenderer` of `scenekit-kotlin/` into `bin/<os>/renderer/`, on macOS only on Apple silicon. It needs what the Kotlin library needs (section 3), CMake with a C++ compiler for the Filament JNI library, and a JDK 25 running Gradle, because `jlink` cuts the Java runtime of the addon out of that JDK. The script installs the library file that `cargo build --message-format=json-render-diagnostics` reports, so Cargo's target directory and target settings (`CARGO_TARGET_DIR`, `CARGO_BUILD_TARGET_DIR`, `CARGO_BUILD_TARGET`, `build.target-dir`, `build.target`) are honoured. The script replaces the library by renaming a new file over it, never by writing into the old one.
3. Restart the editor after the first build. A stale GDExtension placeholder or class cache needs a restart.

The built files under `bin/macos/`, `bin/linux/` and `bin/windows/` are ignored by git.

The native extension registers the editor plugin (`SKPlugin`) by itself, with no `plugin.cfg` and no entry under Project Settings > Plugins. It adds the custom inspector and the menu item Project > Tools > "SceneKit: Export", and marks previews dirty on undo/redo.

The addon requires its native extension (`SKCore` and the other native classes come from `bin/<os>/`). When the library for the running editor's OS and architecture is missing or fails to load, Godot logs `Can't open GDExtension dynamic library` and no SceneKit class exists at all: no node classes, no inspector, no export menu. There is no SceneKit dialog for this case, because no SceneKit code runs without the library. Check that `bin/<os>/` holds the library for your platform (see Addon binary layout); if it does, open an issue at https://github.com/makeevrserg/filament-scenekit/issues with the Godot version, OS and architecture, and the editor Output log.

### Addon binary layout

`bin/scenekit.gdextension` (`entry_symbol = "gdext_rust_init"`, `compatibility_minimum = 4.7`, `reloadable = true`) maps each platform to its library:

| Platform | Library |
|---|---|
| `macos.debug`, `macos.release` | `res://addons/scenekit/bin/macos/libsk_godot.dylib` (universal arm64 + x86_64) |
| `linux.debug.x86_64`, `linux.release.x86_64` | `res://addons/scenekit/bin/linux/libsk_godot.so` |
| `windows.debug.x86_64`, `windows.release.x86_64` | `res://addons/scenekit/bin/windows/sk_godot.dll` |

The Filament host tools have a fixed place next to the library, `<os>` being `macos`, `linux` or `windows`:

```text
res://addons/scenekit/bin/<os>/tools/matc[.exe]
res://addons/scenekit/bin/<os>/tools/basisu[.exe]
```

The release zip carries them from the `busy-app/filament` v1.83.0-fork2.3 archives (`matc` reports material version 83, `basisu` is Basis Universal 2.10.0), with Filament's Apache-2.0 license in `addons/scenekit/licenses/filament/LICENSE`. Always export with the `matc` of the runtime's Filament release (section 2). Limits of those binaries:

- macOS: `matc` and `basisu` are arm64 only, so scene export on macOS supports Apple silicon only. An Intel Mac loads the library and runs the preview, but cannot export.
- Linux: `matc` needs glibc 2.38 or newer (Ubuntu 24.04 or newer).

The exporter looks for each tool in this order and uses the first file that exists:

1. `res://addons/scenekit/bin/<os>/tools/<tool>[.exe]`, the bundled copy. The exporter sets its executable bit on first use when an unzip dropped it.
2. The project setting `scenekit/export/matc_path` or `scenekit/export/basisu_path`, then the environment variable `SCENEKIT_MATC` or `SCENEKIT_BASISU`.
3. `<SCENEKIT_ROOT>/tools/filament/bin/<tool>[.exe]`.

When macOS refuses to run a downloaded tool because of its quarantine flag, the export fails with a message naming the command that removes it. The Filament renderer below carries the same flag, and with it the export writes no picture and the preview stays with Godot. The command removes the flag from the tools and the renderer: `xattr -dr com.apple.quarantine <addon>/bin/macos`. The addon never removes the flag itself.

The Filament renderer that draws the first frame of an export and the Filament preview has a folder of its own:

```text
res://addons/scenekit/bin/<os>/renderer/runtime/    trimmed Java runtime, its licenses in runtime/legal/
res://addons/scenekit/bin/<os>/renderer/jars/       the renderer of scenekit-kotlin and its libraries
res://addons/scenekit/bin/<os>/renderer/natives/    Filament JNI, sk-ffi and JNA libraries
res://addons/scenekit/bin/<os>/renderer/licenses/   licenses of the jars and natives
```

It is the renderer of `scenekit-kotlin`. `sk-godot` starts the Java runtime inside the Godot process on the first export or preview that needs it, and keeps it until the editor quits, so restart the editor after replacing the folder. Nobody has to install Java. It runs on Apple silicon Macs, Linux x86_64 with glibc 2.38 or newer and Windows x86_64. It draws with Metal on macOS and with Vulkan on Linux and Windows, which need a Vulkan driver, whatever graphics API Godot itself uses. The release zip carries it for the three systems. Everything else works without it.

A scene is a `.tscn` with one `SKScene` node (`extends Node3D`). Its inspector has a Preview group (`preview_enabled`, `preview_mode`, `preview_renderer`, `playing`, `preview_clip`, `preview_time`, `preview_speed`). The preview instantiates `SKCore` (`load_json`, `tick`, `node_worlds`, `module_transforms`, `set_binding`, `fire`, ...) and draws the scene with one of two renderers.

### Preview renderer

`preview_renderer` of `SKScene` chooses who draws the preview. The same choice is at the top of the scene's inspector panel. It is saved in the `.tscn`.

| Value | What draws the scene |
|---|---|
| `godot` (default) | Godot meshes and materials that imitate the scene. It works on every platform and shows an edit at once, but colours, lights and materials differ from the app. |
| `filament` | The Filament renderer of `scenekit-kotlin`, the one that draws the scene on Android and desktop. It draws in the same 3D viewport, through the camera of that viewport, in the editor and in the running project. |

Bindings, triggers, Play, speed, restart and the animation mode work the same with both. Switching to Filament starts the scene from its beginning. The grid, the gizmos and the selection outline stay on top of the Filament picture.

The window that Run Preview opens starts with the renderer saved in the scene. To switch it there, use Renderer (Godot or Filament) in the bar at the bottom, or press `G`. The current binding values stay, and nothing is written to the `.tscn`, so the next run starts with the saved renderer again. While Filament is chosen, the card in the top left corner says whether it is preparing, drawing, or why it cannot draw.

- **Delay after an edit.** Filament needs the exported form of the scene, so every edit is prepared in the background. The panel says so, and until the new version is ready the viewport shows the previous one, or the Godot preview when there is none yet. Only materials whose shader changed are compiled again. The first preparation of a scene compiles all of them and takes seconds.
- **Cache.** The compiled materials and the converted images are in `.godot/scenekit/filament` of the project, up to 256 MB each; the oldest files go first. The folder can be deleted at any time.
- **Requirements.** A system the renderer runs on, and `renderer/` and `matc` in the addon (Addon binary layout). The path of the project must consist of characters that the Java runtime can read: on Windows those of the system's code page, unless Windows is set to UTF-8, and on Linux any when Godot runs in a UTF-8 locale, otherwise only ASCII. `JAVA_TOOL_OPTIONS` and `_JAVA_OPTIONS` apply to this Java runtime too: options it refuses keep the renderer off until Godot starts without them. When something is missing or Filament fails, the Godot preview stays and the panel shows the reason. The saved choice does not change. A headless Godot never starts Filament.
- **Camera.** The editor's own "Preview" checkbox of a camera does not move the Filament picture. To look through the scene's camera, use Align Camera in the panel.
- **Background.** Filament shows the background of the scene, black when it has none, and not the preview sky of the editor.
- **Split viewports.** With several 3D viewports open, only the first one shows Filament.
- **Several scenes.** One viewport shows the Filament picture of one `SKScene`. Another one in the same viewport stays with Godot, its panel names the scene that uses the viewport, and it takes over when that scene leaves Filament or fails. A scene that failed keeps the reason in its panel and tries again on its next edit; when another scene uses the viewport by then, it waits for it like any other.
- **Other nodes.** In the editor, Godot nodes that are not part of the SceneKit scene, such as a `MeshInstance3D`, are drawn over the Filament picture and are never hidden behind it. In the running project it is the other way round: the picture covers every 3D node of the viewport, and only 2D nodes and UI are drawn over it.

### Pitfalls (read these)

- **Never run `tools/build_godot_extension.sh` while an editor uses the addon.** The extension is `reloadable = true`, so the running editor hot-reloads the new library mid-session. To check that sk-godot compiles, use `cargo check -p sk-godot` or build into another target dir (`CARGO_TARGET_DIR=/tmp/sk-godot-target cargo build --release -p sk-godot`). Leave the install into `bin/<os>/` to the owner.
- **Never kill the Godot editor.** It may hold unsaved work. Run exports headless against the project instead.
- **Always pass an explicit output path to the headless export.** Without one the exporter writes `<checkout>/build/scenes/<id_safe(scene name)>` (for example `busy_6_1` with underscores), the checkout coming from `SCENEKIT_ROOT` or the `addons/scenekit` symlink (`SKExporter.repo_root()`). Consumers read `godot_<scene>`, so you get a stray folder and a stale scene. Without a checkout, the command-line export (`SKExportCli`) exits 2 and asks for the output path.
- Edit scenes through the editor where you can. Text edits of `.tscn` are possible but must be reloaded in the editor.
- **A project without `.godot/` does not load the extension in a `--main-loop` run.** Godot loads extensions from `.godot/extension_list.cfg`, which only an editor or import run writes. Run `Godot --headless --import --path <project>` once first (or open the project in the editor). On Godot 4.5 to 4.7.2 the first `--headless --import` (or `--headless --editor --quit`) of such a project can exit 134 with signal 11 during shutdown (Godot bug [#111048](https://github.com/godotengine/godot/issues/111048); fix pending in [#123658](https://github.com/godotengine/godot/pull/123658)). By then it has written the import and `extension_list.cfg`, and the next runs exit 0. The windowed editor did not crash in our runs.

### Sample project

`sample/godot` is a Godot project with one scene, `scenes/woolgathering_1_0.tscn`: a meadow with sheep and drifting clouds, modelled after https://woolgathering.charlsyang.com/. Its `addons/scenekit` is a relative symlink to `scenekit-godot/addons/scenekit`, so build the library first (Install, From a checkout, step 2) and then open the project. On Windows clone with `git clone -c core.symlinks=true`; creating symlinks needs Developer Mode or administrator rights.

The background clouds drift on their own. The host app moves the camera, the sheep and the small clouds they turn into through number bindings:

| Bindings | What they do |
|---|---|
| `cam_x`, `cam_y` | Camera offset in metres, smoothed by a spring in the scene; the camera also turns by 1/24 rad per metre |
| `sheep_<0-11>_x`, `_y`, `_z`, `_yaw`, `_size`, `_fat` | One sheep; `size` 0 hides it |
| `cloud_<0-4>_x`, `_y`, `_z`, `_w`, `_h` | A cloud that a sheep turns into; `w` and `h` 0 hide it |
| `pop_<0-1>_x`, `_y`, `_z`, `_t`, `_size` | The puff between the two; `t` runs from 0 to 1 |

`cam_x` and `cam_y` drive the `CameraRig` node, the parent of the camera: a `property` graph node that targets the camera itself cannot move or turn it.

`sample/godot/source` holds the files the textures and the sheep are made from (Blender 5.3, Material Maker). Its `.gdignore` keeps Godot from importing them:

| Folder | Contents |
|---|---|
| `materials` | Material Maker graphs, and the four exported maps that the landscape scenes load |
| `landscape` | `meadow.blend`, `hills.blend` and `clouds.blend` with its `.vdb` volumes, one Blender scene per texture layer, and the scripts that build the same scenes from code and render the layers; a script does not update its `.blend`. The scripts render with Metal, so they need macOS. `hills.py` also draws `sky.png`. `compose.py <renders> <output>` crops and grades the rendered layers into `images/woolgathering` |
| `sheep` | `parts.blend` (separate parts), `sheep.blend` (unwrapped and textured), `sheep_fur.blend` (with the fleece shells), the exported `sheep.glb`, the baked normal map, and the stage scripts with their settings in `sheep.json` |

The sheep stages run in the order `parts.py`, `bake.py`, `fur_tex.py`, `fur.py`. `bake.py` needs the wool and skin maps and `fur_tex.py` the fuzz map: export them from their graphs. `fur_tex.py` and `fur.py` read and write textures in the folder that `bake.py` baked into. `parts.py` needs the generated 3D scan the sheep was cut from, which is not in the repository; start from `parts.blend` instead.

### Compose sample

`sample/compose` plays the same meadow in a Compose Multiplatform app that uses the Kotlin library from source. The `shared` unit holds the screens and the scene bundle, `android` and `desktop` are the entry points. Run it from `scenekit-kotlin/`:

```sh
./gradlew :sample:compose:desktop:run
./gradlew :sample:compose:android:installDebug
```

The Android build packages `sk-ffi` for `arm64-v8a` only unless `-PreleaseBuild=true` is set (section 3, Kotlin library).

### Export

```sh
/Applications/Godot.app/Contents/MacOS/Godot --headless   --path <project>   --main-loop SKExportCli   res://scenes/busy_6_1.tscn --   res://scenes/busy_6_1.tscn "$PWD/build/scenes/godot_busy_6.1"
```

Usage of `SKExportCli`, a native `SceneTree` main loop from the extension (there is no script to pass; `--main-loop SKExportCli` selects it). Godot itself requires a scene to run, so pass the same scene once before `--` (it is only there to satisfy Godot; without it, and without a working `application/run/main_scene`, Godot on macOS waits on a modal alert instead of exiting): `<scene.tscn> -- <scene.tscn> [out_dir|bundle.sks] [--no-matgen]`. An output path ending in `.sks` writes only the bundle; any other path keeps the folder below and writes `<out_dir>.sks` next to it. The output path is required unless the exporter finds a checkout (see Pitfalls). Exit code 0 only when the export, the material compile, the pack and the first frame all succeed; a system without the Filament renderer does not count as a failure. To leave the editor's project untouched, export from a copy of the project in `/tmp`.

In the editor, the inspector's Export button and Project > Tools > "SceneKit: Export" open a save dialog for the bundle: pick the folder and the `.sks` file name, and confirm when the file already exists. The editor remembers the last folder per project. The menu item exports straight to the checkout's `build/scenes/` without a dialog when a checkout is found. The export runs in a background thread; Cancel stops the running `matc` or `basisu`.

The exporter (`SKExporter.write`, or `SKExportJob` in the background):

1. Writes images as PNG under `assets/textures/`, mesh data under `assets/`, and `manifest.json`. It deletes `packed/manifest.json` first, so a failed pack never leaves a stale packed manifest.
2. Compiles the materials with `matc` for desktop (OpenGL and Vulkan, into `materials/`) and for Android (into `materials-mobile/`), as `sk-matgen --compile desktop|android` does.
3. Packs the textures with `basisu` and writes the universal `.sks` bundle, as `sk-pack --bundle` does, if both compiles succeeded.
4. Draws the first frame of the scene with Filament and writes it next to the bundle (First frame below).

Resulting folder:

```
godot_<scene>/
  manifest.json                 full manifest (source of truth)
  assets/textures/*.png         source images
  materials/<id>.mat            generated Filament material source
  materials/<id>[.<variant>].filamat   compiled for Metal (both shader families)
  materials/<id>.params.json    uniforms, samplers, variants, paths
  packed/manifest.json          compact manifest with baked URIs
  packed/materials/*.params.json  runtime-only params
  packed/textures/<n>.ktx2      RGBA8 level 0 (fallback)
  packed/astc/<n>.ktx2          ASTC 4x4 with a full mip chain
  packed/meshes/*.skmesh        baked vertex/index buffers (only for imported meshes)
```

### First frame

Every export that writes `<name>.sks` also writes `<name>.jpg` beside it: the first frame of the scene, for example as the poster that an app shows until the live scene is ready. The renderer is the one of `scenekit-kotlin`, not the Godot preview, and it reads the exported folder.

- The picture is 1206x2622, opaque, JPEG at quality 95. An existing `<name>.jpg` is replaced.
- It shows the scene through its own camera before it plays, with the binding values the preview has at that moment: the values set in the inspector, else the defaults. No trigger is fired.
- It needs a system the renderer runs on, and `renderer/` in the addon (Addon binary layout). Without them the export succeeds, writes no picture, and the log says why.
- When the renderer runs and fails, the bundle stays and the export reports the failure. In both cases an older `<name>.jpg` stays as it is.
- A material without shaders for the graphics API of the system (Metal on macOS, Vulkan on Linux and Windows), or compiled by the `matc` of another Filament release, is such a failure.
- `--no-matgen` writes no bundle and no picture.
- Cancel stops at the next stage of the drawing. The bundle is already written by then and stays, without a new picture.

### sk-matgen

```
sk-matgen <manifest.json> <outDir> [--compile desktop|desktop-mobile|ios|android|validate] [--matc <path>] [--matc-arg <arg>]...
```

| Preset | matc flags |
|---|---|
| `desktop` | `-p all -a metal` |
| `desktop-mobile` | `-p mobile -a metal -O -V motionVectors` |
| `ios` | `-p mobile -a metal` |
| `android` | `-p mobile -a opengl -a vulkan` |
| `validate` | `-p mobile -a opengl -O --variant-filter stereo,motionVectors` |

- It deletes stale `.mat`, `.filamat`, `.params.json` in `outDir` first.
- Every `.mat` gets `variantFilter : [ skinning, stereo ]`. Each params variant carries `key`, a hash of the emitted source; the runtime caches materials by this key across scenes.
- Variants per material (file suffixes): none (generated meshes), `.mesh` (imported meshes), `.instanced` (cloner instances), `.flow` (L-system), `.motion` (cloner motion on the GPU, see section 7).
- The exporter uses the `desktop` Metal preset. **For Android, recompile every `.mat` with `-p mobile -a opengl -a vulkan`** (preset `android`). The example consumer does this in its packaging task.

### sk-pack

```
sk-pack <scene folder> [--basisu <path>]
```

- Writes into `packed.tmp/` and renames to `packed/` only on success.
- **Textures.** Bakes only images that a material sampler references. Decodes PNG and JPEG to RGBA8. Writes `packed/textures/<n>.ktx2` (RGBA8 level 0) and `packed/astc/<n>.ktx2` (ASTC 4x4, full mip chain, via `basisu -ldr_4x4 -mipmap -mip_filter box -ktx2 -ktx2_no_zstandard -srgb|-linear -effort 6`). The colour space comes from the sampler's `srgb` flag; an image sampled both ways fails the pack. It unpacks level 0 and reports PSNR per texture, flagging sRGB textures below 40 dB as `BELOW TARGET`.
- **Meshes.** Bakes imported primitives into `.skmesh` (header `SKM1`): positions, normals, uvs, tangents, ubyte4 colours, u32 indices, bounds.
- **Manifest.** Compact JSON with `baked` fields on images and primitives (description fields `baked_texture_uris` = 12, `baked_astc_texture_uris` = 13, `PrimitiveDesc.baked` = 9).
- **Curl paths.** Loads the packed manifest with motion on for every datablock, takes the traced curl paths and writes them to `bakedCurlPaths` (node uid, slot, cache key, scale bits, per-path lengths, ended indices, base64 little-endian f32 points). The core seeds a curl cache from them only when the key, the scale and every path start (the instance rest position, bit for bit) match; otherwise it traces as before. Saves the initial trace at load (hardwork: 8000 paths, manifest 245 KB to 4.2 MB).
- **Params.** Keeps only `blending`, `variants`, `uniforms`, `samplers` and `paths` that have a uniform.
- **Frame-equality verify** (`core/sk-pack/src/verify.rs`). Loads the source and the packed manifest into two `Session`s. Requires identical `SceneDescription` with the baked fields cleared. Fires every trigger at tick 60. Requires byte-identical encoded `Frame` and data block for 240 ticks at 1/60 s, once without motion and once with motion on for every datablock. Any difference fails the pack.

Example output size (from the handoffs): zen manifest 654 to 376 KB; all scene textures 15.7 MB RGBA8 to 5.2 MB ASTC including mips; worst PSNR 52.4 dB.

## 5. Using the Kotlin library

### Dependencies

```kotlin
// settings.gradle.kts: repositories { mavenLocal(); google(); mavenCentral(); maven("https://reposilite.astrainteractive.ru/releases") }
// commonMain / jvmShared source set of your KMP module:
implementation("com.flipperdevices.scenekit:scenekit-core:0.1.0")
implementation("com.flipperdevices.scenekit:scenekit-compose:0.1.0")
```

- `scenekit-core` exposes coroutines and okio as `api`; on Android also `okio-assetfilesystem`.
- Desktop needs the Filament natives at runtime: `scenekit-jvm-native-runtime-<target>` of the same version. The natives of TrideKit 0.23.0 are Filament 1.81 and do not fit. The desktop backend is Metal on macOS and Vulkan on Linux and Windows (`selectPlatformBackend`), and the desktop jar carries only the build host's `libsk_ffi`.
- The ffi unit publishes consumer R8 rules (`scenekit-kotlin/ffi/consumer-rules.pro`): keep JNA and `uniffi.sk_ffi.**`. The OxiKT runtime (`dev.oxikt:runtime`) ships its own JNA rules as well.

### Minimal Compose example

Not compiled; it shows the real call order from the example consumer.

```kotlin
// One runtime per process: one Filament Engine and one render lane for all scenes.
val runtime = SceneKitRuntime(SceneRuntimeConfig.DEFAULT)

@Composable
fun SceneScreen(context: Context) {
    val scene by produceState<SceneKitScene?>(initialValue = null) {
        val folder = SceneFolder(context.assets.asFileSystem(), "scenekit".toPath() / "busy_6.1")
        val opened = runtime.openScene(folder)          // returns at once, the load runs on the lane
        opened.setRenderSettings(RenderSettings.PERFORMANCE.copy(renderOnlyVisible = true))
        opened.play()                                   // isPlaying starts false
        value = opened
        awaitDispose { opened.close() }
    }
    SceneKitSceneView(scene = scene, modifier = Modifier.fillMaxSize())
}
```

On desktop use `SceneFolder(FileSystem.RESOURCES, "scenekit".toPath() / name)` or `FileSystem.SYSTEM`.

### Public API (scenekit-core)

- `SceneKitRuntime(config)`: `openScene(folder)` returns a `SceneKitScene` before it is loaded; `loadScene(folder)` waits for the load and throws on failure; `close()`. `SceneRuntimeConfig(concurrentLoads, filamentWorkerThreads, backend)`; `DEFAULT` = 1 load at a time, Filament's default worker count, platform backend.
- `SceneBackend`: `OpenGl` (Android default), `Metal` (default on macOS), `Vulkan(pipelineCacheFile: okio.Path)` (default on Linux and Windows, with the cache at `pipeline-cache.bin` in the folder of the system property `scenekit.filament.data.path`, or in `~/.scenekit-filament` without it). On Android Vulkan is opt-in: pass it in the config. The example consumer chooses Vulkan only when the device reports Vulkan 1.1 and a user setting allows it, with the cache at `cacheDir/scenekit/vk-pipeline-cache.bin`.
- `SceneKitScene`:
  - state: `isLoaded`, `isPlaying`, `isClosed`, `failure`, `isFrameShown`, `areProgramsCompiled`, `isVisible`, `renderSettings`, `frameStats`, `frameTotals` (all `StateFlow`), `bindings: List<BindingSpec>`.
  - control: `play()`, `pause()`, `reset()`, `setBinding(name, BindingValue)`, `fire(name)`, `setRenderSettings(settings)`, `setVisible(isVisible)`, `close()`.
  - frame loop (used by `SceneKitSceneView` or your own host): `advance(frameTimeNanos)`, `computeFrameWait(frameTimeNanos)`, `setDisplayRefreshRate(hz)`.
  - `suspend fun captureFrame(maxPixels = Int.MAX_VALUE): SceneCapture?`.
- Android extensions: `SceneKitScene.attach(TextureView | SurfaceView, frameHeight, isVisible): SceneViewBinding`, `renderLooper`.
- Desktop extensions: `SceneKitScene.frames: StateFlow<SceneFrame?>` (RGBA readback) and `resize(width, height, frameHeight)`.
- `BindingSpec`: `Number(name, default, min, max)`, `Bool`, `Choice(options)`, `Trigger`. `BindingValue`: `Number`, `Bool`, `Text`.

### SceneKitSceneView (scenekit-compose)

`SceneKitSceneView(scene: SceneKitScene?, modifier, frameHeight: Dp = Dp.Unspecified)`

- It runs the frame loop: `EVERY_FRAME` while playing or until the first frame is shown, `SETTLE` (2 frames) when paused, `IDLE` when hidden with `renderOnlyVisible`.
- On Android the loop runs on the render lane with a lane `Choreographer` and pauses below lifecycle `STARTED`. It reads the real refresh rate from `Display.getRefreshRate` and sleeps between target frames, so at 30 fps on 120 Hz it wakes about 30 times per second.
- Visibility comes from `onGloballyPositioned` (empty bounds in window = hidden).
- `scene = null` keeps the view (and its surface) composed with nothing attached. Use this to create the view before the scene exists.
- `frameHeight` sets the projection's frame height when the view is taller than the framed area.

### RenderSettings

Defaults mean "as authored". Apply with `scene.setRenderSettings`; the change applies on the next drawn frame.

| Field | Default | Meaning |
|---|---|---|
| `preset` | `SCENE` | Label only (`SCENE, LOW, MEDIUM, HIGH, CUSTOM`); `edited()` sets `CUSTOM`. |
| `renderScale` | 1 | Fraction of the surface size to render at, then upscale. |
| `targetFps` | null | null = every display frame. Use a divisor of the display rate (30 on 60/90/120 Hz). Allowed list: `TARGET_FPS` = 15, 24, 30, 45, 60, 90, 120. |
| `dynamicResolution` | null | Filament dynamic resolution (`enabled, minScale, maxScale, sharpness, homogeneousScaling, quality`). |
| `frameRate` | null | Filament frame-rate options for dynamic resolution. |
| `quality` | all null | `antiAliasing (NONE/FXAA), msaaSamples (1,2,4,8), taa, ssao, bloom, shadows (OFF/PCF/VSM/PCSS/PCFD), dithering, hdrColorBuffer (LOW/MEDIUM 11-11-10, HIGH/ULTRA 16-bit), postProcessing, bloomOptions(resolution, levels, quality, lensFlare), fog, fogColorFromIbl, vignette`. null keeps the scene value. |
| `renderOnlyVisible` | false | Draw only while the host reports the scene visible. |
| `surfaceType` | `TEXTURE_VIEW` | Android surface: `TEXTURE_VIEW` or `SURFACE_VIEW`. |
| `debugLogs` | false | Prints `SceneKitPacing`, `SceneKitFrameCost`, `SceneKitLaneStall`. |

Ready-made values (companion object):

| Value | Content |
|---|---|
| `DEFAULT` | `RenderSettings()`: the scene as authored, full size, every display frame. |
| `MAX_QUALITY` | Full size, every frame, FXAA, MSAA 1, no TAA/SSAO, dithering, HDR HIGH, post-processing on. |
| `BALANCED` | Scale 0.8, every frame, FXAA, dithering, HDR MEDIUM, bloom 128 px / 6 levels / MEDIUM, no lens flare. |
| `PERFORMANCE` | Scale 0.65, 30 fps, no AA, no dithering, shadows OFF, HDR LOW, bloom 128 px / 5 levels / LOW. |
| `BATTERY_SAVER` | `PERFORMANCE` with scale 0.5, 20 fps, bloom off. |

`forPreset(Preset)` is a separate mechanism: `LOW` (0.5, 30 fps, dynamic resolution, no bloom/shadows), `MEDIUM` (0.75, dynamic resolution, PCF shadows), `HIGH` (MSAA 4, SSAO, PCF), `SCENE`/`CUSTOM` = defaults. Do not mix the two up.

The example consumer picks `DEFAULT` on media performance class S+ devices, `PERFORMANCE` on Vulkan 1.1 devices and `BATTERY_SAVER` otherwise, always with `renderOnlyVisible = true`, and sets `debugLogs` only in debug builds.

### Shared engine and visibility

- One `SceneKitRuntime` per process. All its scenes share one Filament `Engine` and one render lane. Materials are cached by params `key` across scenes, so a second scene with the same material does not load it again. A long load on the lane delays the frames of every visible scene; `concurrentLoads` (default 1) bounds parallel loads.
- Keep several scenes loaded only as memory allows (the example consumer keeps 1 to 3 by device RAM) and close the rest.
- Use `renderOnlyVisible = true` for scenes in pagers, lists or behind other screens. A hidden scene gets no draws; on show it restarts its frame clock and draws a fresh frame.
- Before the first frame only what the first frame draws is built. Hidden meshes, modules, L-systems and their materials are built after the first presented frame in 2 ms steps (`SceneKitDeferred`). A hidden scene that never presents still drains this queue in the background.

### TextureView or SurfaceView (Android)

| | `TEXTURE_VIEW` (default) | `SURFACE_VIEW` |
|---|---|---|
| Composition | Drawn by the app's RenderThread into the window, like any view. | Separate SurfaceFlinger layer. |
| Compose alpha, clip, rounded corners, transforms, crossfades | Work. | Expected not to follow Compose layers; z-order is above or below the window. Not tested here. |
| Haze or other blur over the scene | Works (the content is part of the view tree). | Expected not to work (content is not in the view tree). Not tested here. |
| Main-thread stall | A new scene frame shows only after the main thread runs a traversal. The scene freezes for the whole stall. | Buffers can be presented without the main thread. |
| Cost | Every scene frame invalidates the window (about 30 traversals per second at 30 fps). | No window traversal per scene frame. |

Choose `TEXTURE_VIEW` when the scene sits inside animated Compose UI (fades, pagers, glass effects). Try `SURFACE_VIEW` when the scene is full screen and main-thread stalls are the problem, then check z-order, alpha and clipping on a device.

### captureFrame

`scene.captureFrame(maxPixels)` renders the scene's current state once into an offscreen readable swap chain on the lane, downscaled to at most `maxPixels` with the same aspect and framing. It suspends; the main thread never waits for the GPU. It returns null when the scene is not loaded, closed or failed, or when the readback does not arrive within 2 s. `SceneCapture(width, height, frameHeight, rgba)`; convert with `toImageBitmap()` off the main thread. Use it for held frames (a still image while a new view binds) instead of `GraphicsLayer.toImageBitmap()`, which renders synchronously on the main thread.

### Packaging assets

- Android: ship the scene folder under `assets/` and open it with `context.assets.asFileSystem()` (okio-assetfilesystem).
- **Store `.filamat` and `.skmesh` uncompressed:** `androidResources.noCompress += listOf("filamat", "skmesh")`. Compressed entries must be inflated on every read. (`.ktx2` ASTC deflates poorly; adding it saves CPU at about +2.6 MB APK.)
- Compile `.filamat` for Android (`-p mobile -a opengl -a vulkan`). The desktop `.filamat` from the exporter does not work on Android.
- With `packed/manifest.json` present the runtime reads only `packed/manifest.json`, `packed/materials/*.params.json`, `materials/*.filamat`, the baked textures and meshes. You can drop `manifest.json`, `materials/*.params.json`, `materials/*.mat`, `assets/textures/**`, `assets/datablocks/**`. Keep everything else under `assets/` (for example environment maps).
- `packed/textures/**` (RGBA8) is the fallback for GPUs without ASTC. The example consumer drops it because it ships arm64 only and its target GPUs support ASTC LDR. If you drop it, a device without ASTC shows no textures (logs "image missing").
- Example: the consumer's `PackageSceneAssets` task in its `instances/<app>/build.gradle.kts` copies `<checkout>/build/scenes/godot_<name>` to generated assets `scenekit/<name>`, applies the excludes above and runs `matc` for each `.mat`. Its desktop unit syncs the same folders into resources and keeps the desktop `.filamat`.

### Log lines

Most lines are `println` (logcat tag `System.out`). `SceneKit` is a separate `Log.i` tag on Android. Use `adb logcat -s System.out:I SceneKit:I`.

| Line | When | What it tells you |
|---|---|---|
| `SceneKitEngine natives= engine= backend= pipelineCacheLoadedBytes= pipelineCacheRefused=` | once per runtime | Native load and Engine build time. `pipelineCacheLoadedBytes > 0` means the Vulkan pipeline cache of the last run was read and handed to Filament, which still drops it when it is from another GPU or driver. `pipelineCacheRefused=true` means the file was damaged or had another format. Each write logs `SceneKitEngine pipelineCacheWrittenBytes=`; past 8 MB the file is deleted instead. Filament writes the cache only on Engine destroy or after about 120 driver GCs without a new pipeline, so a kill right after the first frame leaves none. |
| `SceneKitLoad scene= engineWait permitWait manifestRead rustLoad description firstFrame look materials imageArrays geometry nodes firstApply finish build` | once per scene, when built | Lane wall-clock per load stage. GPU uploads and pipeline creation are not here; they show in `firstDrawIssued` to `firstPresentedFrame`. |
| `SceneKitTiming scene= opened build surfaceAvailable swapChainBound firstDrawIssued firstFrameProgramsCompiled allProgramsCompiled firstPresentedFrame` | once per scene | Milliseconds from scene start to each first-frame milestone. |
| `SceneKitDeferred scene= steps= calls= total= maxStep=` | once, when deferred work is done | Work moved after the first frame. `maxStep` is the longest lane stall it caused. |
| `SceneKitPacing fps= rendered= capped= missed= dropped= p50= p95= max= vsync=` | every second, `debugLogs` | `rendered` frames drawn, `capped` wasted wakes, `missed` vsyncs missed against the target, `dropped` frames Filament refused. At 30 fps on 120 Hz expect rendered 30, capped 0, missed 0, p95 33.3 ms. A max of 41.7 ms is one late wake. A window that spans a pause prints huge missed/max values; ignore it. |
| `SceneKitFrameCost scene= frames=300 tick= receive= compare= apply= kotlin= uploads= uploadKb= transforms=` | every 300 drawn frames, `debugLogs` | mean/p95/max in microseconds: Rust tick, frame decode, apply; uploads count and KB; transform calls. |
| `SceneKitLaneStall scene= step= draw=` | lane task >= 50 ms, `debugLogs` | A frame that blocked the lane: Rust/apply (step) or Filament (draw). |
| `SceneKitLaneStall bind scene= unbind= create=` | surface bind >= 20 ms, `debugLogs` | Swap chain destroy and create cost on rebind. |
| `SceneKitLaneStall capture render= accepted=` | capture render >= 20 ms, `debugLogs` | Cost of a `captureFrame`. |
| `SceneKitReset scene= restart=` | on `reset()` | Reset cost in microseconds. |
| `SceneKit: render WxH TextureView|SurfaceView, scale ... targetFps= backend=` | on viewport or settings change | What is actually rendered. |
| `SceneKit: display refresh rate <hz>Hz from Display.getRefreshRate` | on display mode change | Refresh rate the pacer uses. |

Error lines worth grepping for: `material file missing`, `material params missing`, `material variant missing`, `baked image ... does not fit`, `baked ASTC image ... does not fit`, `baked mesh unreadable`, `image missing`, `has nothing to draw`, `SceneKit capture failed`.

## 6. Swift renderer on iOS and macOS

The Swift package targets arm64 iOS 17+, iOS Simulator and macOS 14+. Swift uses the same Rust core through UniFFI; an Objective-C++ bridge calls Filament (`busy-app/filament` 1.83.0-fork2.3) on Metal.

From an Apple silicon Mac with Xcode, Rust, `protoc` and XcodeGen:

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
cd scenekit-swift
./build-xcframework.sh
swift test
cd Examples/SceneKitPlayer
mkdir -p Scenes
# Copy each exported folder to Scenes/<name>/ before generating the project.
xcodegen generate
open SceneKitPlayer.xcodeproj
```

**iOS materials.** The default export uses Metal with both shader families (`-p all`), so existing exports still work. To produce mobile-only shaders, run this from the repo root against the full export, before stripping source assets:

```sh
cargo build --release --manifest-path core/Cargo.toml -p sk-matgen
core/target/release/sk-matgen "$scene/manifest.json" "$scene/materials-ios" --compile ios \
    --matc scenekit-swift/build/filament/mac/filament/bin/matc
```

Ship the complete `materials-ios/*.filamat` set alongside the scene. iOS prefers the mobile version of each shader and falls back to `materials/` for missing variants; macOS uses only `materials/`. Keep runtime parameter JSONs in their original locations. Regenerate both shader sets when the manifest changes.

**Playback.** Load on the main actor with `let scene = try await SceneKitScene(folder: url)`, call `scene.play()`, then display `SceneKitSceneView(scene: scene)`. Set `scene.targetFps = 30` to request 30 fps; nil follows the display. Engine work and the display link run on one render thread across scenes.

The SwiftUI view pauses the display link when removed, in the background, or when its render size is zero. On iOS 18+/macOS 15+ it also observes scroll visibility. For covered pages or scroll containers on older systems, pass `isVisible: false` from the host; native view hosts set `isRenderVisible`. Showing the view requests a fresh frame without advancing through the hidden interval. Explicit stepping and capture are independent of view visibility.

Hidden meshes, L-systems and cloner modules are prepared after the first successful draw or capture. Each slice has a 2 ms budget checked **between** objects; one expensive mesh can take longer. Objects shown earlier are built on demand. No timer runs just to build hidden content.

For reproducible headless frames on macOS: `swift run scenekit-capture <scene-folder> <output-prefix> 540 1170 30 90` from `scenekit-swift/`. Physical iPhone pacing and thermal performance have not been measured.

## 7. Performance rules

Each rule was learned on a mid-range Android phone (Mali GPU, 120 Hz). Numbers are from `.ignore/handoff-*.md` and `.ignore/verify-integrated-3.md`.

**Look preservation comes first.** Prove every optimization output-identical, or show the difference is below the noise:

- Rust: `sk-frame-bench <manifest> <seconds> [start] [motion]` prints `data_checksum` and `content_checksum`; compare before and after binaries. `frame_checksum` changes only when the proto schema changes.
- Assets: sk-pack's built-in verify (240 ticks, byte-identical frames) and its PSNR report.
- Renderer: an offscreen capture per frame with a deterministic frame clock, SHA-256 or PSNR per frame (harness in `.ignore/kbench`). Turn dithering and TAA off for exact comparisons.
- Then a device look check (section 8). Desktop Metal and phone GPUs differ in precision.

Rules:

1. **No per-frame allocations or copies.** Reuse buffers on both sides. The data block is read in place; uploads go from regions of that buffer. Removing per-frame copies and compares cut Kotlin per-frame time on zen from about 600 to about 270 us on desktop.
2. **Revisions and changed-only uploads.** Upload a module only when its revision changes, set transforms only for `changed_nodes`, skip decode when `changed` is false. If a cloner's rotation and scale do not change, upload positions only (16 B per row instead of 64 B). Do not upload or draw a generator whose node is hidden or whose world scale is exactly zero.
3. **Move large animated cloners to the GPU.** Eligible cloners (`build_program` in `core/sk-core/src/motion.rs`: a Grid of at most 20000 clones, effector chain [Attract] Curl [Random] with supported, non-animated parameters) run their motion in the `.motion` vertex shader from a static table plus 19 vec4 uniforms (`UNIFORM_SLOTS`). Kotlin enables it per datablock with `SetMotion` when every material of the datablock has the motion variant. Measured on the hardwork scene (handoff): uploads 192 to 43 MB per 300 frames, Rust tick about 1.8 to 0.6 ms (desktop), 290 of 300 start frames identical to the CPU path, worst 55.4 dB.
4. **Match shader precision when hoisting.** Fragment code runs under `precision mediump`; vertex code is `highp`. Noise hashed at 32 bits gives a different field than at 16 bits (peak luminance 82-87 against 73). A computation moved from fragment to vertex must keep the fragment's precision (sk-matgen emits a mediump copy of the noise for vertex use). Turbulence applies `abs()` per octave, so the vertex stage stores signed octaves and the fragment applies `abs`.
5. **Hide fully transparent objects.** An object at alpha 0 still costs full fill rate. Hiding a full-screen sphere after its fade plus the precision-correct hoist took one scene's Start from 12 to 26 fps. `discard` on alpha 0 is not exact when the material writes depth.
6. **Build hidden things lazily.** Only first-frame materials and nodes are built before the first frame; the rest runs after it in 2 ms steps.
7. **Render clock on the render thread.** The Android frame loop runs on the lane's own `Choreographer`, not the main thread. Do not resume Compose coroutines on `AndroidUiDispatcher` for per-tick work: each resume requests a vsync and adds an empty main-thread frame (a 50 Hz state write produced about 70 main frames per second against 38).
8. **Wake only for drawn frames.** The pacer computes the next target vsync and sleeps until shortly before it. At 30 fps on 120 Hz the lane wakes about 30 times per second, not 120.
9. **Held frames and async capture.** While a new view binds its surface, show a captured still (`captureFrame`) and fade the live scene in after `isFrameShown`. Never capture with a main-thread GPU readback.
10. **No main-thread work at startup.** Example: three 1206x2622 poster JPEGs decoded on the main thread at cold start (Compose `painterResource` decodes synchronously). Decode off the main thread. Preload the first scene early, off the main thread.
11. **Blur state per screen.** With one global Haze state, every source in the app reconfigured every effect when a screen started (38 `updateConfiguration` calls in 1.5 s). One state per screen cut it to 10-13.
12. **Baseline profile.** Ship a baseline profile in the app. Compiled (speed-profile) it cut cold start TotalTime by 10-40 ms. Before the profile was compiled, the first launch after install showed lane stalls of 49-71 ms; with speed-profile they were gone. Measure after `cmd package compile -m speed-profile -f <package>` and record the compile state.
13. **Parallel Rust work only where it pays.** Curl tracing and large Random effector passes use up to `min(available_parallelism, 4)` scoped threads (`core/sk-core/src/parallel.rs`); results do not depend on the thread count. Small cloners stay serial. The best count on big.LITTLE phones was not measured.
14. **Measure before you change look-defining state.** Lit shading, blending, culling, depth write and precision change the picture. Ask the owner before changing them.

## 8. Verifying on a device

Desktop numbers do not predict the phone. Assume 5-10x slower CPU work and a different GPU.

### Build and install a release build

```sh
cd scenekit-kotlin && ./gradlew publishToMavenLocal
cd <consumer> && ./gradlew :<app>:assembleRelease
zipalign -f -p 4 app-release-unsigned.apk aligned.apk
apksigner sign --ks ~/.android/debug.keystore --ks-pass pass:android --ks-key-alias androiddebugkey --out signed.apk aligned.apk
adb install -r -d --user 0 signed.apk
adb shell cmd package compile -m speed-profile -f <package>
adb shell dumpsys package <package> | grep -A3 dexopt   # record the compile state
```

- Measure release builds only. Debug builds run Kotlin interpreted and inflate the JVM side.
- Signing with the debug key works for local tests when the installed app has the same signature. A store-installed app has a different signature; installing over it needs an uninstall (data loss). Ask first.
- Multi-user devices (work profile): the app may live in another user. Use `adb install --user <id>`, `am start --user <id>`, `pm list users`.
- Use a fresh process per measured run (`am force-stop`, then launch) and record whether anyone touched the phone.

### Perfetto

- Record with `gfx`, `view`, `dalvik`, `am` atrace categories and frame timeline; start it before the action.
- **Scene frames:** present calls of the scene surface (`QueuePresentKHR` on the thread that presents the scene's swap chain). Count gaps over 50 and 100 ms and the worst gap in a fixed window after the action.
- **UI frames:** presents of the app window (RenderThread `DrawFrames`, SurfaceFlinger frame timeline). With `TEXTURE_VIEW` the user sees a scene frame only after a UI frame latches it.
- Main thread: `Choreographer#doFrame` slices over 16.7 ms and their count per second.
- Do not use `dumpsys gfxinfo` janky percentages. They depend on the vsync deadline (60 Hz halves "jank" without changing any gap) and do not see the scene surface.

### Screen recordings

```sh
adb shell screenrecord --size 540x1200 --time-limit 8 /sdcard/rec.mp4
adb pull /sdcard/rec.mp4
ffmpeg -i rec.mp4 -vf "fps=10,scale=270:-1,tile=6x4" -frames:v 1 grid.png
```

- Use `--size 540x1200` so every recording has the same geometry and crops line up.
- Align frames on the action (tap) time, not on the file start.
- Do not use the `drawtext` filter; the local ffmpeg (8.0.1) is built without it. Label frames outside ffmpeg.
- For look checks compare against a library of recordings of the known-good build; two recordings of the same build already differ.

### simpleperf

simpleperf `--app` needs a debuggable or profileable build. A plain release build cannot be profiled that way; use perfetto there, and remember that debug-build JVM costs are inflated.

### What good looks like

Example consumer, 120 Hz phone, release + speed-profile, 30 fps target, Vulkan backend, the consumer's own quality settings (`.ignore/verify-integrated-3.md`):

| Metric | Value |
|---|---|
| Steady scene fps, gaps > 50 ms (two scenes) | 30.0, 0 (worst gap 42 ms) |
| Steady scene fps, gaps > 50 ms (zen) | 30.1, 4 (worst gap 58 ms; cause not isolated) |
| `SceneKitPacing` steady | rendered 30-31, capped 0-1, missed 0, dropped 0, p95 33.3 ms |
| Main `doFrame` > 16.7 ms while a scene plays | 0 |
| Start (heaviest scene), first 3 s | 27.7-28.0 fps, gaps > 100 ms: 0 |
| `SceneKitFrameCost` tick mean | 3.9-5.1 ms; zen apply mean 9.6 ms (12132 transforms) |
| Cold start `am start -W` TotalTime | 443-495 ms |
| Process start to first scene present | 606-676 ms |
| `SceneKitLoad` build (busy) | 111-148 ms |
| Pause / resume | 0 presents while stopped, first present 41 ms after resume |

Known remaining drops: GPU back-pressure during a full-screen blended effect at Start, and 480-520 ms waits when a card view creates its surface after navigation.

### iOS benchmark against TrideKit

`scenekit-swift/Benchmarks/` holds two apps with one shared harness: `SceneKitBench` (this renderer) and `TrideBench` (TrideKit 0.25.0 from `github.com/trideapp/tride-ios`). They cannot share one Xcode project, because both packages declare a target named `Filament`. Both apps draw full screen at the screen's native scale (the default of both libraries), at 60 fps unless `FPS` is set. TrideKit draws with `renderPolicy: .continuous`.

Scenes: both apps play the same `.trd` files from `reference/trd/<scene>.trd` (gitignored; `TRD_DIR` overrides it). The current set is busy, hardwork and zen of Tride 0.80.0. TrideKit bundles the `.trd` as is; its `TrideMaterials` plugin precompiles the shaders at build time. For this renderer the script unzips the same `.trd`, converts its manifest with `scenekit-tride-converter`, runs `sk-matgen --compile desktop` into `materials/` and `--compile ios` into `materials-ios/`, runs `sk-pack`, and bundles the folder without the top-level `manifest.json`, `assets/textures`, `assets/datablocks` and the material sources. The phone compiles our Metal source on the first run and caches it. It caches the folder in `/tmp/scenekit-bench/scenes/` until the `.trd` or the Filament version changes; it needs `matc` and `basisu` from `scenekit-swift/build-xcframework.sh`. The Godot exports in `Examples/SceneKitPlayer/Scenes` are remakes of these scenes (their exporter writes `scenekitRuntimeVersion` 0.78.0 as a constant), not the same files, so the benchmark does not use them.

```sh
cd scenekit-swift/Benchmarks
TEAM=<team id> ./bench.sh both session            # FPS=30; WORK_SECONDS=300 for a soak
TEAM=<team id> RUNS=5 CLEAN=1 ./bench.sh both cold
TEAM=<team id> ./bench.sh both switch
TEAM=<team id> ./bench.sh both look
TEAM=<team id> ./bench.sh both heat busy            # about 2.5 h per scene: RUNS=3 a side, 10 min rest each
```

The script builds Release, installs on the connected iPhone (`DEVICE=<udid>` to pick one), runs, and writes `.ignore/bench/<time>-<scenario>-<fps>fps/`: console logs, `*.jsonl`, screenshots and `report.md`. `python3 compare.py <folder>` rebuilds the report. The app waits up to 10 minutes for the `nominal` thermal state before it starts.

| Scenario | Steps | Answers |
|---|---|---|
| `cold` | A fresh process per run: load one scene with the session bindings, play, measure 5 s. `RUNS` launches per scene. With `CLEAN=1` run 1 is the first launch after install. | Load time, first frame, launch to first frame, memory, early hitches |
| `session` | The BUSY session per scene: session bindings, 5 s warm-up, `idle` 15 s; fire `start`, `start` 10 s; `work`: `work_elapsed` 0 to 1 once a second for `WORK_SECONDS` (60); `work_rest` true, `rest` 15 s; `pause` true, `pause` 10 s; zen only: fire `finish`, `finale` 10 s; `stop()`, `stopped` 10 s; `play()`, `resumed` 5 s. | Steady pacing, GPU and CPU per frame, the start transition, the cost of a stopped scene, resume latency. With `FPS=30` and a long `WORK_SECONDS`: the 30 fps cost and a soak. |
| `switch` | busy, hardwork, zen three times in a row with the card bindings, 5 s each. | Switch latency, the gap between the old scene's last frame and the new scene's first (`swapGapMs`), memory growth |
| `heat` | Tride Bench's `heat` protocol, one scene per launch: rest `REST_SECONDS` (600) on a black screen, load with the session bindings at `work_elapsed` 1 − 888/3600, fire `start`, `work` for `HEAT_WORK_SECONDS` (888) with `work_elapsed` rising to 1 once a second, then `finale` for `FINALE_SECONDS` (10; zen fires `finish`). 30 fps, pixel scale `PIXEL_SCALE` (2). Runs interleave per scene, TrideKit first (A B B A A B with `RUNS=3`). `heat_report.py` writes `reports/<day>/<sha256>.json` in the `tride-bench-report` v1 format, which Tride's `bench-compare.mjs` reads: TrideKit is side A (release), this renderer side B (tree). | The same numbers as Tride Bench: fps, GPU ms, tick ms/s, CPU, heat timeline, battery |
| `look` | Load with the session bindings without playing, step in 1/60 s steps, screenshot at idle 2 s, start +1 s, start +5 s, `work_elapsed` 0.5 +1 s. | Whether both draw the same picture: PSNR per shot and `look-<shot>.png` (ours, TrideKit, difference) |

The harness measures both libraries with the same host code:

- **Frames.** `CAMetalLayer.nextDrawable` is swizzled. Each drawable reports its `presentedTime` (`timing: presented` in the `load` line). Where drawables have no presented handler (the iOS Simulator), the acquire time stands in (`timing: acquired`).
- **GPU.** `MTLCommandBuffer.commit` is swizzled to add a completed handler; `gpuEndTime - gpuStartTime` is summed per window. GPU time is measured at the current GPU clock, which drops when the load is low: read it together with fps and hitches. The Simulator reports no real GPU time.
- **CPU.** `getrusage` for the process, `thread_info` for the main thread. TrideKit draws on the main thread; this renderer draws on its render lane.
- **Main thread.** A main-thread `CADisplayLink`; `mainLate` counts callbacks later than 1.5 frames.
- **Memory and heat.** `phys_footprint`; `ProcessInfo.thermalState` per second.

Each measured window prints a `window` line: `fps`, frame intervals `p50`/`p95`/`p99`/`maxMs`, `hitches` (intervals over 1.5 frames), `gaps50`, `gpuMsPerFrame`, `cpuPct`, `mainCpuPct`, `mainLate`, `memMB`, and `firstPresentMs` from the window start (the resume latency in `resumed`). `sample` lines give the same per second.

In `heat`: `tickMs` is the core tick (SceneKit `SceneKitFrameStats.tickNanos`, TrideKit `queueTickMs` of its SPI `preparationReport`), `droppedByGpu` is `beginFrame` returning false, `vsyncsMissed` is counted from present intervals, `gpuMs` is GPU time per presented frame from the command buffer hook (Tride Bench reads Filament's own GPU timer, so compare GPU only inside one of our reports). `python3 heat_report.py --self-check <Tride Bench report.json>` checks that the minute and phase sums match Tride's. The phone charges over the cable, so a cabled run is a `charger` run; Tride's verdict scope reads battery runs. `reference/trd/*.trd` are not the flagship files (busy 6.3, hardwork 9.3, zen 5.3) unless you put those there.

Not covered yet: several views at once, touches, energy. Instruments' Metal System Trace over a cable works with both apps.

## 9. Conventions for agents

- **Notes and handoffs go in `.ignore/`** (gitignored): `.ignore/handoff-<topic>.md`, reports in `.ignore/reports/`, logs in `.ignore/logs/`. Write what changed, what was measured (with commands and numbers), what was not run, and the device checks still to do. Treat older handoffs as history: the code may have moved on; check the code.
- **Commits:** `[FEAT] Imperative title` or `[CHORE] ...` (see `git log`), one change per commit. Commit only when asked.
- **Do not commit build outputs:** `core/target/`, `build/`, `scenekit-kotlin/**/build/`, `.gradle`, `.kotlin`, `local.properties`, `tools/filament/`.
- **Markdown is ignored.** `.gitignore` line 15 is `*.md`, so this README is ignored too. To track it, add `!/README.md` to `.gitignore` or run `git add -f README.md`; both need the owner's go-ahead.
- **Proto compatibility:** keep field numbers stable. When you remove a field, add `reserved <n>;` (as `Frame` does with 7 and 9). Add new fields with new numbers only. Rust and Kotlin read the same files.
- **Kotlin style in the library:** `explicitApi()`; okio for files (`SceneFolder`), not `java.io`; no `Any` in APIs; no callbacks where a `suspend` function or `Flow` fits; periodic diagnostics behind `debugLogs`.
- **Rust style:** the workspace lints deny `unsafe_code`, `unwrap`, `expect` and `panic`. Return errors.
- **Searching:** read files by path and use the codebase-memory graph (index `scenekit-kotlin`). Recursive shell searches may be denied by the permission check; when a call is denied, stop that line and report it.
- **Shared state:** the Godot editor, the phone and the mavenLocal artifacts are shared with the owner and other agents. Do not kill the editor, do not rebuild the loaded GDExtension in place, do not wipe app data or other apps' caches, and leave the device as you found it.
- **Look changes need the owner.** Anything that changes pixels (precision, blending, presets, scene edits) needs a frame comparison and the owner's decision.

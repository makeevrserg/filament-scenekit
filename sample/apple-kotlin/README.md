# SceneKitKMPSample

A SwiftUI app for iOS 17 and macOS 14 (arm64) that uses the Kotlin-built `SceneKitKMP.xcframework` of the Gradle unit `:scenekit-apple-ui`: what an iOS developer sees of the Kotlin library. It shows one `SceneKitMetalView` with a toggle for `isRenderVisible` and a picker for `pixelScale` (Auto is `nil`).

The view plays the first bundled `.sks` scene (`SceneKitMetalView.load(path:)`), rendered by the Kotlin library with Filament through Metal. Generators, L-systems and deformers are not rendered on Apple yet.

Bundle id `com.flipperdevices.scenekit.kmpsample`, scheme `SceneKitKMPSample`. The Xcode project is generated from `project.yml` by XcodeGen and is not in git.

## Prerequisites

- An Apple silicon Mac with Xcode.
- Rust with the targets `aarch64-apple-ios` and `aarch64-apple-ios-sim` (`rustup target add aarch64-apple-ios aarch64-apple-ios-sim`), a JDK and the rest of the Kotlin build's tools (root `README.md`, section 3, Tools).
- XcodeGen: `brew install xcodegen`.

## Build the XCFramework

The app links the debug XCFramework (`scenekit-kotlin/apple-ui/build/XCFrameworks/debug/SceneKitKMP.xcframework`) in every configuration. Xcode does not build it: run Gradle before the first build and again after every Kotlin change. From the repository root:

```sh
cd scenekit-kotlin
./gradlew :scenekit-apple-ui:assembleSceneKitKMPDebugXCFramework
```

## Add a scene (optional)

`.sks` files in `sample/apple-kotlin/Scenes/` (gitignored, an optional folder reference) are bundled as `Scenes/`. A `.sks` bundle is not in git: export the scene with the Godot addon (root `README.md`, section 4, Export) with an `out_dir` that ends in `.sks`, for example `"$PWD/build/scenes/godot_flipper_swim_1.0.sks"` for the scene `flipper_swim_1_0` of the sample Godot project. Without that suffix the exporter writes the folder and the bundle `<out_dir>.sks` next to it (not with `--no-matgen`).

Copy it before generating the project. From `sample/apple-kotlin`:

```sh
mkdir -p Scenes
scene=../../build/scenes/godot_flipper_swim_1.0.sks
if [ -f "$scene" ]; then cp "$scene" Scenes/; fi
```

## Generate the project

From `sample/apple-kotlin`, again after changing `project.yml` or adding a scene:

```sh
xcodegen generate
```

## Run from Xcode

```sh
open SceneKitKMPSample.xcodeproj
```

Pick the `SceneKitKMPSample` scheme and a Mac or an iOS simulator destination, then Run.

## Run from the console

The commands run from `sample/apple-kotlin` and build into `.build/` (gitignored).

macOS:

```sh
xcodebuild -project SceneKitKMPSample.xcodeproj -scheme SceneKitKMPSample \
    -destination 'platform=macOS,arch=arm64' -derivedDataPath .build build
open .build/Build/Products/Debug/SceneKitKMPSample.app
```

iOS simulator:

```sh
xcodebuild -project SceneKitKMPSample.xcodeproj -scheme SceneKitKMPSample \
    -destination 'platform=iOS Simulator,name=iPhone 17 Pro' -derivedDataPath .build \
    CODE_SIGNING_ALLOWED=NO build
xcrun simctl boot 'iPhone 17 Pro'
open -a Simulator
xcrun simctl install booted .build/Build/Products/Debug-iphonesimulator/SceneKitKMPSample.app
xcrun simctl launch --console booted com.flipperdevices.scenekit.kmpsample
```

`simctl boot` fails when the simulator is already booted; skip it then. `--console` keeps the app's output in the terminal until the app exits.

A physical iPhone needs signing: set a development team for the target in Xcode (Signing & Capabilities) and run from Xcode.

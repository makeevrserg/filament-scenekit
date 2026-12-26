// swift-tools-version:5.9
import PackageDescription

let package = Package(
    name: "SceneKitCore",
    platforms: [.iOS(.v17), .macOS(.v14)],
    products: [
        .library(name: "SceneKitCore", targets: ["SceneKitCore"]),
        .library(name: "SceneKitRenderer", targets: ["SceneKitRenderer"]),
        .library(name: "SceneKitEmbed", type: .dynamic, targets: ["SceneKitEmbed"]),
    ],
    dependencies: [
        .package(url: "https://github.com/apple/swift-protobuf.git", from: "1.43.0"),
    ],
    targets: [
        .binaryTarget(name: "SkFFI", path: "SkFFI.xcframework"),
        .binaryTarget(name: "Filament", path: "Filament.xcframework"),
        .target(name: "SceneKitCore", dependencies: ["SkFFI"]),
        .target(
            name: "SceneKitFilament",
            dependencies: ["Filament"],
            cxxSettings: [.unsafeFlags(["-fno-rtti"])],
            linkerSettings: [
                .linkedLibrary("c++"),
                .linkedFramework("Metal"),
                .linkedFramework("QuartzCore"),
                .linkedFramework("CoreVideo"),
                .linkedFramework("OpenGL", .when(platforms: [.macOS])),
                .linkedFramework("AppKit", .when(platforms: [.macOS])),
                .linkedFramework("IOKit", .when(platforms: [.macOS])),
                .linkedFramework("IOSurface", .when(platforms: [.macOS])),
                .linkedFramework("UIKit", .when(platforms: [.iOS])),
                .linkedFramework("OpenGLES", .when(platforms: [.iOS])),
            ]
        ),
        .target(
            name: "SceneKitRenderer",
            dependencies: ["SceneKitCore", "SceneKitFilament", .product(name: "SwiftProtobuf", package: "swift-protobuf")]
        ),
        .target(name: "SceneKitEmbed", dependencies: ["SceneKitRenderer"]),
        .executableTarget(name: "scenekit-capture", dependencies: ["SceneKitRenderer"]),
        .testTarget(name: "SceneKitCoreTests", dependencies: ["SceneKitCore"]),
        .testTarget(name: "SceneKitRendererTests", dependencies: ["SceneKitRenderer"]),
    ],
    cxxLanguageStandard: .cxx20
)

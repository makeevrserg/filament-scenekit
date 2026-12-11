// swift-tools-version:5.9
import PackageDescription

let package = Package(
    name: "SceneKitCore",
    platforms: [.iOS(.v15), .macOS(.v13)],
    products: [.library(name: "SceneKitCore", targets: ["SceneKitCore"])],
    targets: [
        .binaryTarget(name: "SkFFI", path: "SkFFI.xcframework"),
        .target(name: "SceneKitCore", dependencies: ["SkFFI"]),
        .testTarget(name: "SceneKitCoreTests", dependencies: ["SceneKitCore"]),
    ]
)

// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "roz",
    platforms: [.macOS(.v13)],
    targets: [
        .executableTarget(name: "roz"),
        .testTarget(name: "rozTests", dependencies: ["roz"])
    ]
)

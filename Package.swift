// swift-tools-version:5.10
import PackageDescription

let package = Package(
    name: "KeyC4ster",
    platforms: [.macOS(.v13)],
    targets: [
        .executableTarget(name: "KeyC4ster", path: "Sources/KeyC4ster")
    ]
)

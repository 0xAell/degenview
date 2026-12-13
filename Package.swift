// swift-tools-version: 5.9
import PackageDescription

// Give SwiftPM and CodeQL a build for the Swift sources. Cargo still links the
// bridge through build.rs, with the same module name, Swift mode and OS target.
let readmeFiles = [
    "README.md", "drive.py", "encode.py", "mcp_client.py", "record.sh", "recorder.py",
    "seed.py", "sheet.py",
]
let tutorialFiles = [
    "README.md", "common.py", "compose.py", "drive.py", "make.sh", "probe.py", "record.py",
    "tts.py", "tutorials",
]

let package = Package(
    name: "DegenViewSwift",
    platforms: [.macOS(.v14)],
    products: [.library(name: "DVSync", type: .static, targets: ["DVSync"])],
    targets: [
        .target(name: "DVSync", path: "native/swift"),
        .executableTarget(name: "ReadmeMouse", path: "tools/readme-gif",
                          exclude: readmeFiles + ["winlist.swift"], sources: ["mouse.swift"]),
        .executableTarget(name: "ReadmeWinlist", path: "tools/readme-gif",
                          exclude: readmeFiles + ["mouse.swift"], sources: ["winlist.swift"]),
        .executableTarget(name: "TutorialTopAt", path: "tools/tutorial-video",
                          exclude: tutorialFiles + ["winlist.swift"], sources: ["topat.swift"]),
        .executableTarget(name: "TutorialWinlist", path: "tools/tutorial-video",
                          exclude: tutorialFiles + ["topat.swift"], sources: ["winlist.swift"]),
    ]
)

// swift-tools-version:5.9
//
// The DiskInfo app. It links the Rust core as a static library
// (target/release/libdiskinfo_ffi.a), so build it with scripts/build-app.sh, which
// compiles the Rust part first and passes the library path to the linker.

import PackageDescription

let package = Package(
    name: "DiskInfo",
    platforms: [.macOS(.v13)],
    targets: [
        // C declarations of the Rust core (crates/diskinfo-ffi/include/diskinfo.h).
        .systemLibrary(name: "CDiskInfo", path: "Sources/CDiskInfo"),
        .executableTarget(
            name: "DiskInfo",
            dependencies: ["CDiskInfo"],
            path: "Sources/DiskInfo",
            linkerSettings: [
                .linkedFramework("IOKit"),
                .linkedFramework("CoreFoundation"),
            ]
        ),
    ]
)

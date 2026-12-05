// swift-tools-version:5.9
//
// The DiskInfoMac app. It links the Rust core as a static library
// (target/release/libdiskinfo_ffi.a), so build it with scripts/build-app.sh, which
// compiles the Rust part first and passes the library path to the linker.

import PackageDescription

let package = Package(
    name: "DiskInfoMac",
    platforms: [.macOS(.v13)],
    targets: [
        // C declarations of the Rust core (crates/diskinfo-ffi/include/diskinfo.h).
        .systemLibrary(name: "CDiskInfo", path: "Sources/CDiskInfo"),
        .executableTarget(
            name: "DiskInfoMac",
            dependencies: ["CDiskInfo"],
            path: "Sources/DiskInfoMac",
            linkerSettings: [
                .linkedFramework("IOKit"),
                .linkedFramework("CoreFoundation"),
            ]
        ),
    ]
)

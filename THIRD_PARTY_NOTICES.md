# Third-party notices

## CrystalDiskInfo

Parts of DiskInfoMac are ported from CrystalDiskInfo
(<https://github.com/hiyohiyo/CrystalDiskInfo>):

* the NVMe health evaluation (`CAtaSmart::CheckDiskStatus` in `AtaSmart.cpp`),
* the per-attribute status rules of the NVMe S.M.A.R.T. list (`DiskInfoDlgUpdate.cpp`),
* the default thresholds (`DiskInfoDlgInit.cpp`),
* the NVMe attribute IDs and names (01h-0Fh).

The port lives mainly in `crates/diskinfo-core/src/health.rs` and
`crates/diskinfo-core/src/nvme.rs`. CrystalDiskInfo is distributed under the following
license:

```text
MIT License

Copyright (c) 2008-2023 hiyohiyo

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

"CrystalDiskInfo" and "Crystal Dew World" are names of their respective owner. They are
used here only to describe what DiskInfoMac is inspired by; no endorsement is implied.
DiskInfoMac does not include CrystalDiskInfo's artwork, icons or themes.

## Rust crates

DiskInfoMac depends on the following crates, each under the MIT and/or Apache-2.0 license:
`core-foundation`, `core-foundation-sys`, `serde`, `serde_json`, `clap` and their
dependencies. Run `cargo tree` for the complete list.

## Apple interfaces

The IOKit NVMe SMART interface identifiers and vtable layout
(`IONVMeSMARTInterface`, from Apple's `NVMeSMARTLibExternal.h`) are declared from scratch in
`crates/diskinfo-core/src/macos/ffi.rs`. No Apple source code is included.

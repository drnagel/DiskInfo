//! Minimal hand-written bindings to the parts of IOKit that DiskInfo uses.
//!
//! The NVMe SMART plug-in (`IONVMeSMARTInterface`) is a CFPlugIn/COM-style interface
//! shipped by Apple in `NVMeSMARTLibExternal.h` (IOKit storage family). Its UUIDs and
//! vtable layout are interface facts used by every macOS SMART tool; they are declared
//! here from scratch.

#![allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    dead_code,
    clippy::upper_case_acronyms
)]

use std::os::raw::{c_char, c_int, c_void};

use core_foundation_sys::base::{CFAllocatorRef, CFTypeRef};
use core_foundation_sys::dictionary::{CFDictionaryRef, CFMutableDictionaryRef};
use core_foundation_sys::string::CFStringRef;
use core_foundation_sys::uuid::{CFUUIDBytes, CFUUIDGetConstantUUIDWithBytes, CFUUIDRef};

pub type kern_return_t = c_int;
pub type IOReturn = kern_return_t;
pub type mach_port_t = u32;
pub type io_object_t = mach_port_t;
pub type io_iterator_t = io_object_t;
pub type io_registry_entry_t = io_object_t;
pub type io_service_t = io_object_t;
pub type boolean_t = c_int;
pub type HRESULT = i32;
pub type IOOptionBits = u32;

pub const KERN_SUCCESS: kern_return_t = 0;
/// `kIOReturnNoResources`
pub const kIOReturnNoResources: IOReturn = 0xE00002BE_u32 as IOReturn;
pub const IO_OBJECT_NULL: io_object_t = 0;
/// `kIOMainPortDefault` (formerly `kIOMasterPortDefault`) is defined as 0.
pub const kIOMainPortDefault: mach_port_t = 0;
pub const kIOServicePlane: &[u8] = b"IOService\0";

#[link(name = "IOKit", kind = "framework")]
extern "C" {
    pub fn IOServiceMatching(name: *const c_char) -> CFMutableDictionaryRef;
    /// Consumes one reference to `matching`.
    pub fn IOServiceGetMatchingServices(
        main_port: mach_port_t,
        matching: CFDictionaryRef,
        existing: *mut io_iterator_t,
    ) -> kern_return_t;
    /// Matching dictionary for one registry entry ID (`uint64_t`).
    pub fn IORegistryEntryIDMatching(entry_id: u64) -> CFMutableDictionaryRef;
    pub fn IOIteratorNext(iterator: io_iterator_t) -> io_object_t;
    pub fn IOObjectRelease(object: io_object_t) -> kern_return_t;
    pub fn IOObjectConformsTo(object: io_object_t, class_name: *const c_char) -> boolean_t;
    pub fn IORegistryEntryCreateCFProperty(
        entry: io_registry_entry_t,
        key: CFStringRef,
        allocator: CFAllocatorRef,
        options: IOOptionBits,
    ) -> CFTypeRef;
    /// The returned parent is retained and must be released.
    pub fn IORegistryEntryGetParentEntry(
        entry: io_registry_entry_t,
        plane: *const c_char,
        parent: *mut io_registry_entry_t,
    ) -> kern_return_t;
    pub fn IORegistryEntryGetChildIterator(
        entry: io_registry_entry_t,
        plane: *const c_char,
        iterator: *mut io_iterator_t,
    ) -> kern_return_t;
    pub fn IOCreatePlugInInterfaceForService(
        service: io_service_t,
        plugin_type: CFUUIDRef,
        interface_type: CFUUIDRef,
        the_interface: *mut *mut *mut IOCFPlugInInterface,
        the_score: *mut i32,
    ) -> kern_return_t;
    pub fn IODestroyPlugInInterface(interface: *mut *mut IOCFPlugInInterface) -> kern_return_t;
}

type QueryInterfaceFn =
    unsafe extern "C" fn(this: *mut c_void, iid: CFUUIDBytes, ppv: *mut *mut c_void) -> HRESULT;
type RefCountFn = unsafe extern "C" fn(this: *mut c_void) -> u32;

/// `IOCFPlugInInterface` (IOKit/IOCFPlugIn.h).
#[repr(C)]
pub struct IOCFPlugInInterface {
    pub _reserved: *mut c_void,
    pub QueryInterface: Option<QueryInterfaceFn>,
    pub AddRef: Option<RefCountFn>,
    pub Release: Option<RefCountFn>,
    pub version: u16,
    pub revision: u16,
    pub Probe: *const c_void,
    pub Start: *const c_void,
    pub Stop: *const c_void,
}

/// `IONVMeSMARTInterface` (IOKit/storage/nvme/NVMeSMARTLibExternal.h).
/// Only the leading part of the vtable is declared; the remaining slots are reserved.
#[repr(C)]
pub struct IONVMeSMARTInterface {
    pub _reserved: *mut c_void,
    pub QueryInterface: Option<QueryInterfaceFn>,
    pub AddRef: Option<RefCountFn>,
    pub Release: Option<RefCountFn>,
    pub version: u16,
    pub revision: u16,
    /// Fills a 512-byte SMART / Health Information log page.
    pub SMARTReadData: Option<unsafe extern "C" fn(this: *mut c_void, data: *mut u8) -> IOReturn>,
    /// Fills a 4096-byte Identify structure (namespace 0 = controller).
    pub GetIdentifyData:
        Option<unsafe extern "C" fn(this: *mut c_void, data: *mut u8, ns: u32) -> IOReturn>,
    pub reserved0: u64,
    pub reserved1: u64,
    /// `num_dwords` is zero based.
    pub GetLogPage: Option<
        unsafe extern "C" fn(
            this: *mut c_void,
            data: *mut c_void,
            log_id: u32,
            num_dwords: u32,
        ) -> IOReturn,
    >,
}

/// Property key that marks a registry entry offering the NVMe SMART user client.
pub const NVME_SMART_CAPABLE_KEY: &str = "NVMe SMART Capable";
/// Property key that marks a registry entry offering the ATA SMART user client.
pub const ATA_SMART_CAPABLE_KEY: &str = "SMART Capable";

#[allow(clippy::too_many_arguments)]
fn uuid(b: [u8; 16]) -> CFUUIDRef {
    // Constant UUIDs are owned by CoreFoundation and must not be released.
    unsafe {
        CFUUIDGetConstantUUIDWithBytes(
            std::ptr::null(),
            b[0],
            b[1],
            b[2],
            b[3],
            b[4],
            b[5],
            b[6],
            b[7],
            b[8],
            b[9],
            b[10],
            b[11],
            b[12],
            b[13],
            b[14],
            b[15],
        )
    }
}

/// `kIOCFPlugInInterfaceID`: C244E858-109C-11D4-91D4-0050E4C6426F
pub fn io_cf_plugin_interface_id() -> CFUUIDRef {
    uuid([
        0xC2, 0x44, 0xE8, 0x58, 0x10, 0x9C, 0x11, 0xD4, 0x91, 0xD4, 0x00, 0x50, 0xE4, 0xC6, 0x42,
        0x6F,
    ])
}

/// `kIONVMeSMARTUserClientTypeID`: AA0FA6F9-C2D6-457F-B10B-59A13253292F
pub fn nvme_smart_user_client_type_id() -> CFUUIDRef {
    uuid([
        0xAA, 0x0F, 0xA6, 0xF9, 0xC2, 0xD6, 0x45, 0x7F, 0xB1, 0x0B, 0x59, 0xA1, 0x32, 0x53, 0x29,
        0x2F,
    ])
}

/// `kIONVMeSMARTInterfaceID`: CCD1DB19-FD9A-4DAF-BF95-12454B230AB6
pub fn nvme_smart_interface_id() -> CFUUIDRef {
    uuid([
        0xCC, 0xD1, 0xDB, 0x19, 0xFD, 0x9A, 0x4D, 0xAF, 0xBF, 0x95, 0x12, 0x45, 0x4B, 0x23, 0x0A,
        0xB6,
    ])
}

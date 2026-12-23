//! Reading NVMe health data through Apple's NVMe SMART user client.

use std::os::raw::c_void;

use core_foundation_sys::uuid::CFUUIDGetUUIDBytes;

use super::ffi::*;
use super::registry::{kr_hex, IoObject};
use crate::error_log::{ERROR_ENTRY_LEN, MAX_ERROR_ENTRIES};
use crate::nvme::{IDENTIFY_LEN, SMART_LOG_LEN};

/// NVMe log identifier of the Error Information page.
const LOG_ID_ERROR: u32 = 0x01;
/// NVMe log identifier of the SMART / Health Information page.
const LOG_ID_SMART: u32 = 0x02;

/// An open connection to the NVMe SMART plug-in of one drive.
/// The plug-in and interface are released on drop.
pub struct NvmeSmartClient {
    plugin: *mut *mut IOCFPlugInInterface,
    iface: *mut *mut IONVMeSMARTInterface,
}

impl NvmeSmartClient {
    /// Opens the plug-in on a registry entry that has the `NVMe SMART Capable` property.
    pub fn open(entry: &IoObject) -> Result<Self, String> {
        let mut plugin: *mut *mut IOCFPlugInInterface = std::ptr::null_mut();
        let mut score: i32 = 0;
        let kr = unsafe {
            IOCreatePlugInInterfaceForService(
                entry.raw(),
                nvme_smart_user_client_type_id(),
                io_cf_plugin_interface_id(),
                &mut plugin,
                &mut score,
            )
        };
        if kr != KERN_SUCCESS || plugin.is_null() {
            return Err(format!(
                "could not open the NVMe SMART plug-in ({})",
                kr_hex(kr)
            ));
        }

        let mut iface: *mut c_void = std::ptr::null_mut();
        let hr = unsafe {
            let query = (**plugin).QueryInterface;
            match query {
                Some(query) => query(
                    plugin as *mut c_void,
                    CFUUIDGetUUIDBytes(nvme_smart_interface_id()),
                    &mut iface,
                ),
                None => -1,
            }
        };
        if hr != 0 || iface.is_null() {
            unsafe { IODestroyPlugInInterface(plugin) };
            return Err(format!(
                "the NVMe SMART interface is not available (HRESULT {hr:#x})"
            ));
        }

        Ok(NvmeSmartClient {
            plugin,
            iface: iface as *mut *mut IONVMeSMARTInterface,
        })
    }

    fn vtable(&self) -> &IONVMeSMARTInterface {
        // SAFETY: `iface` was returned non-null by QueryInterface and stays valid until drop.
        unsafe { &**self.iface }
    }

    /// Identify Controller data (4096 bytes).
    pub fn identify_controller(&self) -> Result<Vec<u8>, String> {
        let f = self
            .vtable()
            .GetIdentifyData
            .ok_or("GetIdentifyData is not implemented")?;
        let mut buf = vec![0u8; IDENTIFY_LEN];
        let kr = unsafe { f(self.iface as *mut c_void, buf.as_mut_ptr(), 0) };
        if kr != KERN_SUCCESS {
            return Err(format!("GetIdentifyData failed ({})", kr_hex(kr)));
        }
        Ok(buf)
    }

    /// SMART / Health Information log page (512 bytes).
    /// Uses `SMARTReadData` and falls back to `GetLogPage(02h)`.
    pub fn smart_log(&self) -> Result<Vec<u8>, String> {
        let mut buf = vec![0u8; SMART_LOG_LEN];
        let mut first_error = None;

        if let Some(f) = self.vtable().SMARTReadData {
            let kr = unsafe { f(self.iface as *mut c_void, buf.as_mut_ptr()) };
            if kr == KERN_SUCCESS {
                return Ok(buf);
            }
            first_error = Some(format!("SMARTReadData failed ({})", kr_hex(kr)));
        }

        self.log_page(LOG_ID_SMART, SMART_LOG_LEN)
            .map_err(|e| match first_error {
                Some(first) => format!("{first}; {e}"),
                None => e,
            })
    }

    /// The newest entries of the Error Information log page, up to `capacity` (the number
    /// the drive says it keeps) or [`MAX_ERROR_ENTRIES`]. Many drives support it, but
    /// Apple's internal SSDs refuse the request.
    pub fn error_log(&self, capacity: u16) -> Result<Vec<u8>, String> {
        let entries = usize::from(capacity).clamp(1, MAX_ERROR_ENTRIES);
        self.log_page(LOG_ID_ERROR, entries * ERROR_ENTRY_LEN)
    }

    /// Reads the first `len` bytes (a multiple of 4) of a log page.
    fn log_page(&self, log_id: u32, len: usize) -> Result<Vec<u8>, String> {
        let f = self
            .vtable()
            .GetLogPage
            .ok_or("GetLogPage is not implemented")?;
        let mut buf = vec![0u8; len];
        let dwords_zero_based = (len / 4 - 1) as u32;
        let kr = unsafe {
            f(
                self.iface as *mut c_void,
                buf.as_mut_ptr() as *mut c_void,
                log_id,
                dwords_zero_based,
            )
        };
        if kr != KERN_SUCCESS {
            return Err(format!("GetLogPage({log_id:02X}h) failed ({})", kr_hex(kr)));
        }
        Ok(buf)
    }
}

impl Drop for NvmeSmartClient {
    fn drop(&mut self) {
        unsafe {
            if let Some(release) = (**self.iface).Release {
                release(self.iface as *mut c_void);
            }
            IODestroyPlugInInterface(self.plugin);
        }
    }
}

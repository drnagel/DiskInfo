//! C ABI for the DiskInfoMac app.
//!
//! The interface is deliberately tiny: one call returns a JSON document describing
//! every drive, and one call frees that string. The Swift side decodes it with
//! `Codable`. Keeping the boundary to plain C strings avoids code generators and
//! keeps the ABI stable as the data model grows (new JSON fields are ignored by
//! older decoders).
//!
//! See `include/diskinfo.h` for the C declarations.

use std::ffi::{c_char, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};

use diskinfo_core::report::{self, ReportOptions};
use diskinfo_core::{scan, Disk, ScanOptions, Thresholds};
use serde::Serialize;

/// Bumped when the JSON layout changes incompatibly.
pub const SCHEMA_VERSION: u32 = 1;

#[derive(Serialize)]
struct Envelope<'a> {
    schema_version: u32,
    core_version: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    disks: Option<Vec<Disk>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

fn envelope_json(result: Result<Vec<Disk>, String>) -> String {
    let (disks, error) = match result {
        Ok(d) => (Some(d), None),
        Err(e) => (None, Some(e)),
    };
    let env = Envelope {
        schema_version: SCHEMA_VERSION,
        core_version: env!("CARGO_PKG_VERSION"),
        disks,
        error,
    };
    serde_json::to_string(&env).unwrap_or_else(|e| {
        format!(r#"{{"schema_version":{SCHEMA_VERSION},"error":"serialization failed: {e}"}}"#)
    })
}

/// Builds the JSON report. Separated from the `extern` function for testing.
pub fn scan_json(
    include_virtual: bool,
    alarm_temperature_celsius: i32,
    life_caution_percent: u8,
) -> String {
    let opts = ScanOptions {
        include_virtual,
        thresholds: Thresholds {
            alarm_temperature_celsius,
            life_caution_percent,
        },
    };
    let result = catch_unwind(AssertUnwindSafe(|| scan(&opts)))
        .map_err(|_| "internal error while scanning drives".to_string())
        .and_then(|r| r.map_err(|e| e.to_string()));
    envelope_json(result)
}

fn into_c_string(s: String) -> *mut c_char {
    // JSON never contains interior NUL bytes (they are escaped), but stay defensive.
    CString::new(s.replace('\0', ""))
        .expect("NUL bytes removed")
        .into_raw()
}

/// Applies the CrystalDiskInfo defaults for out-of-range values.
fn effective_thresholds(alarm_temperature_celsius: i32, life_caution_percent: u8) -> (i32, u8) {
    let alarm = if alarm_temperature_celsius > 0 {
        alarm_temperature_celsius
    } else {
        Thresholds::SSD.alarm_temperature_celsius
    };
    let life = if life_caution_percent > 0 {
        life_caution_percent
    } else {
        Thresholds::SSD.life_caution_percent
    };
    (alarm, life)
}

/// Scans all drives and returns the plain-text report (same as `diskinfo --no-color`).
pub fn scan_report(
    include_virtual: bool,
    alarm_temperature_celsius: i32,
    life_caution_percent: u8,
    show_serial: bool,
) -> String {
    let opts = ScanOptions {
        include_virtual,
        thresholds: Thresholds {
            alarm_temperature_celsius,
            life_caution_percent,
        },
    };
    let report_opts = ReportOptions {
        color: false,
        show_serial,
        serial_hint: None,
    };
    match catch_unwind(AssertUnwindSafe(|| scan(&opts))) {
        Ok(Ok(disks)) => report::full(&disks, &report_opts),
        Ok(Err(e)) => format!("DiskInfoMac: drives could not be read: {e}\n"),
        Err(_) => "DiskInfoMac: internal error while scanning drives\n".to_string(),
    }
}

/// Scans all drives and returns a UTF-8 JSON document.
///
/// Pass `alarm_temperature_celsius <= 0` or `life_caution_percent == 0` to use the
/// CrystalDiskInfo defaults (60 °C, 10 %). The returned string must be released with
/// [`diskinfo_string_free`]. Never returns NULL.
#[no_mangle]
pub extern "C" fn diskinfo_scan_json(
    include_virtual: bool,
    alarm_temperature_celsius: i32,
    life_caution_percent: u8,
) -> *mut c_char {
    let (alarm, life) = effective_thresholds(alarm_temperature_celsius, life_caution_percent);
    into_c_string(scan_json(include_virtual, alarm, life))
}

/// Scans all drives and returns the plain-text report used by "Copy Report".
/// Serial numbers are masked unless `show_serial` is true. Same threshold rules and
/// ownership as [`diskinfo_scan_json`]. Never returns NULL.
#[no_mangle]
pub extern "C" fn diskinfo_scan_report(
    include_virtual: bool,
    alarm_temperature_celsius: i32,
    life_caution_percent: u8,
    show_serial: bool,
) -> *mut c_char {
    let (alarm, life) = effective_thresholds(alarm_temperature_celsius, life_caution_percent);
    into_c_string(scan_report(include_virtual, alarm, life, show_serial))
}

/// Frees a string returned by this library. Passing NULL is allowed.
///
/// # Safety
/// `s` must be NULL or a pointer previously returned by `diskinfo_scan_json` or
/// `diskinfo_scan_report`,
/// and must not be used afterwards.
#[no_mangle]
pub unsafe extern "C" fn diskinfo_string_free(s: *mut c_char) {
    if !s.is_null() {
        drop(CString::from_raw(s));
    }
}

/// Version of the Rust core, as a static NUL-terminated string (do not free).
#[no_mangle]
pub extern "C" fn diskinfo_core_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr() as *const c_char
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_envelope_is_valid_json() {
        let json = envelope_json(Err("boom".into()));
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["schema_version"], SCHEMA_VERSION);
        assert_eq!(v["error"], "boom");
        assert!(v.get("disks").is_none());
    }

    #[test]
    fn ok_envelope_has_disks() {
        let v: serde_json::Value = serde_json::from_str(&envelope_json(Ok(vec![]))).unwrap();
        assert_eq!(v["disks"], serde_json::json!([]));
        assert!(v.get("error").is_none());
    }

    #[test]
    fn c_strings_round_trip() {
        let p = diskinfo_scan_json(false, 0, 0);
        assert!(!p.is_null());
        let s = unsafe { std::ffi::CStr::from_ptr(p) }
            .to_str()
            .unwrap()
            .to_owned();
        unsafe { diskinfo_string_free(p) };
        let v: serde_json::Value = serde_json::from_str(&s).unwrap();
        assert_eq!(v["schema_version"], SCHEMA_VERSION);
    }

    #[test]
    fn report_is_plain_text() {
        let p = diskinfo_scan_report(false, 0, 0, false);
        assert!(!p.is_null());
        let s = unsafe { std::ffi::CStr::from_ptr(p) }
            .to_str()
            .unwrap()
            .to_owned();
        unsafe { diskinfo_string_free(p) };
        assert!(s.starts_with("DiskInfoMac"));
        assert!(!s.contains('\x1b'));
    }

    #[test]
    fn defaults_apply_to_out_of_range_thresholds() {
        assert_eq!(effective_thresholds(0, 0), (60, 10));
        assert_eq!(effective_thresholds(-5, 0), (60, 10));
        assert_eq!(effective_thresholds(55, 20), (55, 20));
    }

    #[test]
    fn version_is_nul_terminated() {
        let v = unsafe { std::ffi::CStr::from_ptr(diskinfo_core_version()) };
        assert_eq!(v.to_str().unwrap(), env!("CARGO_PKG_VERSION"));
    }
}

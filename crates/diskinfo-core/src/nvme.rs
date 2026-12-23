//! Parsing of the NVMe structures returned by the drive:
//!
//! * the **SMART / Health Information log page** (Log Identifier 02h, 512 bytes), and
//! * the **Identify Controller** data structure (CNS 01h, 4096 bytes).
//!
//! Offsets follow the NVM Express Base Specification. All multi-byte fields are
//! little-endian. This module is pure Rust and has no platform dependencies, so it
//! can be unit-tested anywhere.

use serde::Serialize;

pub const SMART_LOG_LEN: usize = 512;
pub const IDENTIFY_LEN: usize = 4096;

/// One NVMe "data unit" is 1000 logical blocks of 512 bytes.
pub const DATA_UNIT_BYTES: u64 = 512 * 1000;

/// Decoded SMART / Health Information log page (NVMe log 02h).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NvmeSmartLog {
    /// Bit field: 0 spare below threshold, 1 temperature, 2 reliability degraded,
    /// 3 read-only, 4 volatile backup failed, 5 persistent memory region read-only.
    pub critical_warning: u8,
    /// Composite temperature in Kelvin (0 = not reported).
    pub composite_temperature_kelvin: u16,
    /// Available spare capacity, percent.
    pub available_spare: u8,
    /// Available spare threshold, percent.
    pub available_spare_threshold: u8,
    /// Vendor estimate of life used, percent. May exceed 100.
    pub percentage_used: u8,
    pub data_units_read: u64,
    pub data_units_written: u64,
    pub host_read_commands: u64,
    pub host_write_commands: u64,
    /// Minutes.
    pub controller_busy_time: u64,
    pub power_cycles: u64,
    pub power_on_hours: u64,
    pub unsafe_shutdowns: u64,
    pub media_errors: u64,
    pub error_log_entries: u64,
    /// Minutes spent above the warning composite temperature threshold.
    pub warning_temperature_minutes: u32,
    /// Minutes spent above the critical composite temperature threshold.
    pub critical_temperature_minutes: u32,
    /// Temperature sensors 1-8 in Kelvin (0 = not implemented).
    pub temperature_sensors_kelvin: [u16; 8],
    /// Times the controller entered light thermal throttling (thermal management temperature 1).
    pub thermal_throttle_light_count: u32,
    /// Times the controller entered heavy thermal throttling (thermal management temperature 2).
    pub thermal_throttle_heavy_count: u32,
    /// Total seconds spent in light thermal throttling.
    pub thermal_throttle_light_seconds: u32,
    /// Total seconds spent in heavy thermal throttling.
    pub thermal_throttle_heavy_seconds: u32,
}

fn u16_le(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([b[off], b[off + 1]])
}

fn u32_le(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(b[off..off + 4].try_into().expect("slice length"))
}

/// Reads a 128-bit little-endian counter and saturates it to `u64`.
/// (A u64 of 512 kB data units is ~9.4 zettabytes, far beyond any real drive.)
fn u128_le_sat(b: &[u8], off: usize) -> u64 {
    let v = u128::from_le_bytes(b[off..off + 16].try_into().expect("slice length"));
    u64::try_from(v).unwrap_or(u64::MAX)
}

/// Converts Kelvin to whole degrees Celsius; `None` when the value is not reported.
pub fn kelvin_to_celsius(kelvin: u16) -> Option<i32> {
    if kelvin == 0 {
        return None;
    }
    let c = i32::from(kelvin) - 273;
    // CrystalDiskInfo treats implausible readings as "not available".
    if c > 200 {
        None
    } else {
        Some(c)
    }
}

impl NvmeSmartLog {
    pub fn parse(buf: &[u8]) -> Result<Self, String> {
        if buf.len() < SMART_LOG_LEN {
            return Err(format!(
                "SMART log too short: {} bytes (expected {SMART_LOG_LEN})",
                buf.len()
            ));
        }
        let mut sensors = [0u16; 8];
        for (i, s) in sensors.iter_mut().enumerate() {
            *s = u16_le(buf, 200 + i * 2);
        }
        Ok(NvmeSmartLog {
            critical_warning: buf[0],
            composite_temperature_kelvin: u16_le(buf, 1),
            available_spare: buf[3],
            available_spare_threshold: buf[4],
            percentage_used: buf[5],
            data_units_read: u128_le_sat(buf, 32),
            data_units_written: u128_le_sat(buf, 48),
            host_read_commands: u128_le_sat(buf, 64),
            host_write_commands: u128_le_sat(buf, 80),
            controller_busy_time: u128_le_sat(buf, 96),
            power_cycles: u128_le_sat(buf, 112),
            power_on_hours: u128_le_sat(buf, 128),
            unsafe_shutdowns: u128_le_sat(buf, 144),
            media_errors: u128_le_sat(buf, 160),
            error_log_entries: u128_le_sat(buf, 176),
            warning_temperature_minutes: u32_le(buf, 192),
            critical_temperature_minutes: u32_le(buf, 196),
            temperature_sensors_kelvin: sensors,
            thermal_throttle_light_count: u32_le(buf, 216),
            thermal_throttle_heavy_count: u32_le(buf, 220),
            thermal_throttle_light_seconds: u32_le(buf, 224),
            thermal_throttle_heavy_seconds: u32_le(buf, 228),
        })
    }

    pub fn temperature_celsius(&self) -> Option<i32> {
        kelvin_to_celsius(self.composite_temperature_kelvin)
    }

    /// Readings of the extra temperature sensors as (sensor number, °C).
    pub fn sensor_temperatures(&self) -> Vec<(u8, i32)> {
        self.temperature_sensors_kelvin
            .iter()
            .enumerate()
            .filter_map(|(i, &k)| kelvin_to_celsius(k).map(|c| (i as u8 + 1, c)))
            .collect()
    }

    /// Total host reads in bytes.
    pub fn bytes_read(&self) -> u64 {
        self.data_units_read.saturating_mul(DATA_UNIT_BYTES)
    }

    /// Total host writes in bytes.
    pub fn bytes_written(&self) -> u64 {
        self.data_units_written.saturating_mul(DATA_UNIT_BYTES)
    }

    /// Remaining life as CrystalDiskInfo computes it: `100 - percentage_used`, floored at 0.
    pub fn life_percent(&self) -> u8 {
        100u8.saturating_sub(self.percentage_used)
    }

    /// Names of the critical-warning bits that are set.
    pub fn critical_warning_flags(&self) -> Vec<&'static str> {
        const NAMES: [&str; 6] = [
            "available spare below threshold",
            "temperature outside safe range",
            "reliability degraded",
            "media placed in read-only mode",
            "volatile memory backup failed",
            "persistent memory region read-only",
        ];
        NAMES
            .iter()
            .enumerate()
            .filter(|(bit, _)| self.critical_warning & (1 << bit) != 0)
            .map(|(_, name)| *name)
            .collect()
    }
}

/// The fields of Identify Controller that DiskInfo displays.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NvmeIdentify {
    pub pci_vendor_id: u16,
    pub serial: String,
    pub model: String,
    pub firmware: String,
    /// NVMe version as (major, minor), when reported.
    pub version: Option<(u16, u8)>,
    /// Total NVM capacity in bytes, when reported.
    pub total_capacity_bytes: Option<u64>,
    /// Dataset Management command supported (TRIM / deallocate).
    pub supports_trim: bool,
    /// A volatile write cache is present.
    pub volatile_write_cache: bool,
    /// Warning composite temperature threshold (WCTEMP) in °C, set by the manufacturer.
    pub warning_temperature_celsius: Option<i32>,
    /// Critical composite temperature threshold (CCTEMP) in °C, set by the manufacturer.
    pub critical_temperature_celsius: Option<i32>,
    /// Number of entries the Error Information log can hold (1-256).
    pub error_log_capacity: u16,
}

/// NVMe text fields are ASCII, space padded and sometimes NUL padded.
fn ascii_field(b: &[u8]) -> String {
    let s: String = b
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| {
            if c.is_ascii_graphic() || c == b' ' {
                c as char
            } else {
                '?'
            }
        })
        .collect();
    s.trim().to_string()
}

impl NvmeIdentify {
    pub fn parse(buf: &[u8]) -> Result<Self, String> {
        if buf.len() < IDENTIFY_LEN {
            return Err(format!(
                "Identify data too short: {} bytes (expected {IDENTIFY_LEN})",
                buf.len()
            ));
        }
        let ver = u32_le(buf, 80);
        let version = if ver == 0 {
            None
        } else {
            Some(((ver >> 16) as u16, ((ver >> 8) & 0xff) as u8))
        };
        let tnvmcap = u128_le_sat(buf, 280);
        let oncs = u16_le(buf, 520);
        let vwc = buf[525];
        Ok(NvmeIdentify {
            pci_vendor_id: u16_le(buf, 0),
            serial: ascii_field(&buf[4..24]),
            model: ascii_field(&buf[24..64]),
            firmware: ascii_field(&buf[64..72]),
            version,
            total_capacity_bytes: (tnvmcap != 0).then_some(tnvmcap),
            supports_trim: oncs & (1 << 2) != 0,
            volatile_write_cache: vwc & 1 != 0,
            warning_temperature_celsius: kelvin_to_celsius(u16_le(buf, 266)),
            critical_temperature_celsius: kelvin_to_celsius(u16_le(buf, 268)),
            // Stored zero based.
            error_log_capacity: u16::from(buf[262]) + 1,
        })
    }

    pub fn standard(&self) -> String {
        match self.version {
            Some((major, minor)) => format!("NVM Express {major}.{minor}"),
            None => "NVM Express".to_string(),
        }
    }
}

/// One row of the S.M.A.R.T. table, using the IDs and names CrystalDiskInfo
/// assigns to the NVMe health log fields (01h-0Fh).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NvmeAttribute {
    pub id: u8,
    pub name: &'static str,
    pub raw: u64,
    /// Human-friendly rendering of the raw value.
    pub display: String,
    pub status: crate::model::HealthStatus,
}

/// Builds the attribute table. Status per row is filled in by [`crate::health`].
pub fn attributes(log: &NvmeSmartLog) -> Vec<NvmeAttribute> {
    use crate::model::HealthStatus::Good;
    let temp = match log.temperature_celsius() {
        Some(c) => format!("{} K ({c} °C)", log.composite_temperature_kelvin),
        None => "not reported".to_string(),
    };
    let row = |id: u8, name: &'static str, raw: u64, display: String| NvmeAttribute {
        id,
        name,
        raw,
        display,
        status: Good,
    };
    vec![
        row(
            0x01,
            "Critical Warning",
            log.critical_warning.into(),
            format!("0x{:02X}", log.critical_warning),
        ),
        row(
            0x02,
            "Composite Temperature",
            log.composite_temperature_kelvin.into(),
            temp,
        ),
        row(
            0x03,
            "Available Spare",
            log.available_spare.into(),
            format!("{} %", log.available_spare),
        ),
        row(
            0x04,
            "Available Spare Threshold",
            log.available_spare_threshold.into(),
            format!("{} %", log.available_spare_threshold),
        ),
        row(
            0x05,
            "Percentage Used",
            log.percentage_used.into(),
            format!("{} %", log.percentage_used),
        ),
        row(
            0x06,
            "Data Units Read",
            log.data_units_read,
            format!(
                "{} ({})",
                log.data_units_read,
                crate::format::bytes(log.bytes_read())
            ),
        ),
        row(
            0x07,
            "Data Units Written",
            log.data_units_written,
            format!(
                "{} ({})",
                log.data_units_written,
                crate::format::bytes(log.bytes_written())
            ),
        ),
        row(
            0x08,
            "Host Read Commands",
            log.host_read_commands,
            log.host_read_commands.to_string(),
        ),
        row(
            0x09,
            "Host Write Commands",
            log.host_write_commands,
            log.host_write_commands.to_string(),
        ),
        row(
            0x0A,
            "Controller Busy Time",
            log.controller_busy_time,
            format!("{} min", log.controller_busy_time),
        ),
        row(
            0x0B,
            "Power Cycles",
            log.power_cycles,
            log.power_cycles.to_string(),
        ),
        row(
            0x0C,
            "Power On Hours",
            log.power_on_hours,
            format!("{} h", log.power_on_hours),
        ),
        row(
            0x0D,
            "Unsafe Shutdowns",
            log.unsafe_shutdowns,
            log.unsafe_shutdowns.to_string(),
        ),
        row(
            0x0E,
            "Media and Data Integrity Errors",
            log.media_errors,
            log.media_errors.to_string(),
        ),
        row(
            0x0F,
            "Number of Error Information Log Entries",
            log.error_log_entries,
            log.error_log_entries.to_string(),
        ),
    ]
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Builds a synthetic, anonymous SMART log page for tests.
    pub fn sample_log() -> Vec<u8> {
        let mut b = vec![0u8; SMART_LOG_LEN];
        b[0] = 0; // critical warning
        b[1..3].copy_from_slice(&311u16.to_le_bytes()); // 38 °C
        b[3] = 100; // available spare
        b[4] = 99; // threshold
        b[5] = 3; // percentage used
        b[32..48].copy_from_slice(&94_162_000u128.to_le_bytes());
        b[48..64].copy_from_slice(&77_871_000u128.to_le_bytes());
        b[112..128].copy_from_slice(&1_284u128.to_le_bytes());
        b[128..144].copy_from_slice(&3_912u128.to_le_bytes());
        b[144..160].copy_from_slice(&41u128.to_le_bytes());
        b[200..202].copy_from_slice(&313u16.to_le_bytes());
        b[216..220].copy_from_slice(&3u32.to_le_bytes());
        b[224..228].copy_from_slice(&95u32.to_le_bytes());
        b
    }

    pub fn sample_identify() -> Vec<u8> {
        let mut b = vec![0u8; IDENTIFY_LEN];
        b[0..2].copy_from_slice(&0x106Bu16.to_le_bytes());
        b[4..24].copy_from_slice(b"TESTSERIAL0000000000");
        let mut model = [b' '; 40];
        model[..18].copy_from_slice(b"EXAMPLE SSD 1TB   ");
        b[24..64].copy_from_slice(&model);
        b[64..72].copy_from_slice(b"1.0.0   ");
        b[80..84].copy_from_slice(&0x0001_0400u32.to_le_bytes()); // 1.4
        b[280..296].copy_from_slice(&1_000_555_581_440u128.to_le_bytes());
        b[520..522].copy_from_slice(&0b0000_0100u16.to_le_bytes()); // DSM
        b[525] = 1;
        b[262] = 63;
        b[266..268].copy_from_slice(&357u16.to_le_bytes()); // 84 °C
        b[268..270].copy_from_slice(&358u16.to_le_bytes()); // 85 °C
        b
    }

    #[test]
    fn parses_smart_log() {
        let log = NvmeSmartLog::parse(&sample_log()).unwrap();
        assert_eq!(log.temperature_celsius(), Some(38));
        assert_eq!(log.available_spare, 100);
        assert_eq!(log.available_spare_threshold, 99);
        assert_eq!(log.percentage_used, 3);
        assert_eq!(log.life_percent(), 97);
        assert_eq!(log.power_cycles, 1_284);
        assert_eq!(log.power_on_hours, 3_912);
        assert_eq!(log.unsafe_shutdowns, 41);
        assert_eq!(log.bytes_read(), 94_162_000 * 512_000);
        assert_eq!(log.temperature_sensors_kelvin[0], 313);
        assert_eq!(log.sensor_temperatures(), vec![(1, 40)]);
        assert_eq!(log.thermal_throttle_light_count, 3);
        assert_eq!(log.thermal_throttle_light_seconds, 95);
        assert_eq!(log.thermal_throttle_heavy_count, 0);
        assert!(log.critical_warning_flags().is_empty());
    }

    #[test]
    fn rejects_short_buffers() {
        assert!(NvmeSmartLog::parse(&[0u8; 100]).is_err());
        assert!(NvmeIdentify::parse(&[0u8; 100]).is_err());
    }

    #[test]
    fn life_never_underflows() {
        let mut b = sample_log();
        b[5] = 255;
        assert_eq!(NvmeSmartLog::parse(&b).unwrap().life_percent(), 0);
    }

    #[test]
    fn decodes_critical_warning_bits() {
        let mut b = sample_log();
        b[0] = 0b0000_1001;
        let flags = NvmeSmartLog::parse(&b).unwrap().critical_warning_flags();
        assert_eq!(
            flags,
            vec![
                "available spare below threshold",
                "media placed in read-only mode"
            ]
        );
    }

    #[test]
    fn parses_identify() {
        let id = NvmeIdentify::parse(&sample_identify()).unwrap();
        assert_eq!(id.warning_temperature_celsius, Some(84));
        assert_eq!(id.critical_temperature_celsius, Some(85));
        assert_eq!(id.error_log_capacity, 64);
        assert_eq!(id.pci_vendor_id, 0x106B);
        assert_eq!(id.serial, "TESTSERIAL0000000000");
        assert_eq!(id.model, "EXAMPLE SSD 1TB");
        assert_eq!(id.firmware, "1.0.0");
        assert_eq!(id.version, Some((1, 4)));
        assert_eq!(id.standard(), "NVM Express 1.4");
        assert!(id.supports_trim);
        assert!(id.volatile_write_cache);
    }

    #[test]
    fn builds_fifteen_attributes() {
        let log = NvmeSmartLog::parse(&sample_log()).unwrap();
        let attrs = attributes(&log);
        assert_eq!(attrs.len(), 15);
        assert_eq!(attrs[0].id, 0x01);
        assert_eq!(attrs[14].id, 0x0F);
        assert_eq!(attrs[1].display, "311 K (38 °C)");
    }
}

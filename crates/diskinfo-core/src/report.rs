//! Plain-text reports, shared by the `diskinfo` CLI and the app's "Copy Report".

use std::fmt::Write as _;

use crate::error_log::NvmeErrorLog;
use crate::format::{bytes, duration_seconds, thousands};
use crate::model::{mask_serial, Disk, HealthStatus, Protocol, SmartData};
use crate::nvme::{NvmeIdentify, NvmeSmartLog};

/// How a report is rendered.
#[derive(Debug, Clone, Default)]
pub struct ReportOptions {
    /// Use ANSI colors (terminals only).
    pub color: bool,
    /// Show full serial numbers instead of masked ones.
    pub show_serial: bool,
    /// Note printed after a masked serial, e.g. "(--show-serial to reveal)".
    pub serial_hint: Option<String>,
}

struct Painter {
    color: bool,
}

impl Painter {
    fn status(&self, status: HealthStatus, text: &str) -> String {
        if !self.color {
            return text.to_string();
        }
        let code = match status {
            HealthStatus::Good => "32",
            HealthStatus::Caution => "33",
            HealthStatus::Bad => "31",
            HealthStatus::Unknown => "90",
        };
        format!("\x1b[1;{code}m{text}\x1b[0m")
    }

    fn dim(&self, text: &str) -> String {
        if self.color {
            format!("\x1b[2m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }

    fn bold(&self, text: &str) -> String {
        if self.color {
            format!("\x1b[1m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }
}

/// "Good (97 %)", or just the status word when life is unknown.
pub fn health_text(disk: &Disk) -> String {
    match disk.health.life_percent {
        Some(life) if disk.health.status != HealthStatus::Unknown => {
            format!("{} ({life} %)", disk.health.status.label())
        }
        _ => disk.health.status.label().to_string(),
    }
}

/// "38 °C" or "--".
pub fn temperature_text(disk: &Disk) -> String {
    match disk.health.temperature_celsius {
        Some(c) => format!("{c} °C"),
        None => "--".to_string(),
    }
}

/// Replaces serial numbers with their masked form (see [`mask_serial`]).
pub fn redact_serials(disk: &mut Disk) {
    if let Some(s) = &disk.serial {
        disk.serial = Some(mask_serial(s));
    }
    if let Some(SmartData::Nvme {
        identify: Some(id), ..
    }) = &mut disk.smart
    {
        id.serial = mask_serial(&id.serial);
    }
}

/// One line per drive.
pub fn brief(disks: &[Disk], opts: &ReportOptions) -> String {
    let p = Painter { color: opts.color };
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{}",
        p.bold(&format!(
            "{:<8} {:<16} {:<7} {:<10} {:<14} MODEL",
            "DISK", "HEALTH", "TEMP", "SIZE", "INTERFACE"
        ))
    );
    for d in disks {
        let health = format!("{:<16}", health_text(d));
        let temp = format!("{:<7}", temperature_text(d));
        let _ = writeln!(
            out,
            "{:<8} {} {} {:<10} {:<14} {}",
            d.bsd_name.as_deref().unwrap_or("-"),
            p.status(d.health.status, &health),
            p.status(d.health.temperature_status, &temp),
            d.size_bytes.map(bytes).unwrap_or_else(|| "-".into()),
            d.connection_label(),
            d.model
        );
    }
    out
}

/// "Thermal" lines of the full report: extra sensors, the drive's own limits and throttling.
pub fn thermal_lines(log: &NvmeSmartLog, identify: Option<&NvmeIdentify>) -> Vec<(String, String)> {
    let mut lines = Vec::new();
    let sensors: Vec<String> = log
        .sensor_temperatures()
        .iter()
        .map(|(n, c)| format!("#{n} {c} °C"))
        .collect();
    if !sensors.is_empty() {
        lines.push(("Temp Sensors".into(), sensors.join(", ")));
    }
    if let Some(id) = identify {
        let limit = |c: Option<i32>| c.map_or("----".to_string(), |c| format!("{c} °C"));
        if id.warning_temperature_celsius.is_some() || id.critical_temperature_celsius.is_some() {
            lines.push((
                "Drive Temp Limits".into(),
                format!(
                    "warning {}, critical {}",
                    limit(id.warning_temperature_celsius),
                    limit(id.critical_temperature_celsius)
                ),
            ));
        }
    }
    lines.push((
        "Time Over Limits".into(),
        format!(
            "warning {} min, critical {} min",
            thousands(log.warning_temperature_minutes.into()),
            thousands(log.critical_temperature_minutes.into())
        ),
    ));
    lines.push((
        "Thermal Throttling".into(),
        format!(
            "light {}× ({}), heavy {}× ({})",
            log.thermal_throttle_light_count,
            duration_seconds(log.thermal_throttle_light_seconds.into()),
            log.thermal_throttle_heavy_count,
            duration_seconds(log.thermal_throttle_heavy_seconds.into())
        ),
    ));
    lines
}

/// Error log entries printed per drive; the JSON output has all of them.
const REPORT_ERROR_ENTRIES: usize = 10;

/// "Error Log" lines of the full report: a summary, then the newest entries.
/// `total` is the lifetime counter of the health log (attribute 0Fh).
pub fn error_log_lines(error_log: Option<&NvmeErrorLog>, total: u64) -> Vec<(String, String)> {
    let Some(error_log) = error_log else {
        return vec![(
            "Error Log".into(),
            "not available (the drive or macOS refused the request)".into(),
        )];
    };
    let count = error_log.entries.len();
    if count == 0 {
        let summary = match total {
            0 => "empty".to_string(),
            n => format!("empty ({} logged over the drive's life)", thousands(n)),
        };
        return vec![("Error Log".into(), summary)];
    }
    let mut lines = vec![(
        "Error Log".into(),
        format!(
            "{count} {}, {} about stored data",
            if count == 1 { "entry" } else { "entries" },
            error_log.media_error_count()
        ),
    )];
    for e in error_log.entries.iter().take(REPORT_ERROR_ENTRIES) {
        let lba = e.lba.map_or(String::new(), |lba| format!(", LBA {lba}"));
        lines.push((
            format!("#{}", e.error_count),
            format!(
                "{} ({} queue, status {:X}/{:02X}h{lba})",
                e.description,
                e.queue_label(),
                e.status_code_type,
                e.status_code
            ),
        ));
    }
    if count > REPORT_ERROR_ENTRIES {
        lines.push((
            String::new(),
            format!("... and {} older", count - REPORT_ERROR_ENTRIES),
        ));
    }
    lines
}

/// Full report in the style of CrystalDiskInfo's "Copy" output.
pub fn full(disks: &[Disk], opts: &ReportOptions) -> String {
    let p = Painter { color: opts.color };
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{}",
        p.bold(&format!(
            "DiskInfo {} - disk health report",
            env!("CARGO_PKG_VERSION")
        ))
    );
    if disks.is_empty() {
        let _ = writeln!(out, "\nNo physical drives found.");
        return out;
    }
    let rule = "-".repeat(78);
    for (i, d) in disks.iter().enumerate() {
        let _ = writeln!(out, "\n{rule}");
        let _ = writeln!(
            out,
            " ({}) {} : {}{}",
            i + 1,
            p.bold(&d.model),
            d.size_bytes
                .map(bytes)
                .unwrap_or_else(|| "unknown size".into()),
            d.bsd_name
                .as_ref()
                .map(|n| format!("  [{n}]"))
                .unwrap_or_default()
        );
        let _ = writeln!(out, "{rule}");

        let mut line = |label: &str, value: String| {
            let _ = writeln!(out, "  {label:>18} : {value}");
        };
        line("Model", d.model.clone());
        line(
            "Firmware",
            d.firmware.clone().unwrap_or_else(|| "----".into()),
        );
        let serial = match &d.serial {
            None => "----".to_string(),
            Some(s) if opts.show_serial => s.clone(),
            Some(s) => match &opts.serial_hint {
                Some(hint) => format!("{} {}", mask_serial(s), p.dim(hint)),
                None => mask_serial(s),
            },
        };
        line("Serial Number", serial);
        let protocol = match d.protocol {
            Protocol::Nvme => "NVM Express",
            Protocol::Ata => "ATA",
            Protocol::None => "----",
        };
        line("Interface", protocol.into());
        let location = match d.internal {
            Some(true) => " (internal)",
            Some(false) => " (external)",
            None => "",
        };
        line("Connection", format!("{}{location}", d.connection_label()));
        if let Some(name) = d.enclosure.as_ref().and_then(|e| e.name()) {
            line("Enclosure", name);
        }
        line(
            "Standard",
            d.standard.clone().unwrap_or_else(|| "----".into()),
        );
        line(
            "Features",
            if d.features.is_empty() {
                "----".into()
            } else {
                d.features.join(", ")
            },
        );
        line(
            "Media",
            match d.solid_state {
                Some(true) => "SSD".into(),
                Some(false) => "HDD".into(),
                None => "----".into(),
            },
        );

        if let Some(SmartData::Nvme { log, .. }) = &d.smart {
            line("Total Host Reads", bytes(log.bytes_read()));
            line("Total Host Writes", bytes(log.bytes_written()));
            line(
                "Power On Count",
                format!("{} count", thousands(log.power_cycles)),
            );
            line(
                "Power On Hours",
                format!("{} hours", thousands(log.power_on_hours)),
            );
        }

        line("Health Status", p.status(d.health.status, &health_text(d)));
        let temp_label = format!(
            "{} ({})",
            temperature_text(d),
            d.health.temperature_status.label()
        );
        line(
            "Temperature",
            p.status(d.health.temperature_status, &temp_label),
        );
        for reason in &d.health.reasons {
            line("", p.dim(&format!("- {reason}")));
        }

        if let Some(SmartData::Nvme {
            identify,
            attributes,
            log,
            error_log,
        }) = &d.smart
        {
            let _ = writeln!(out, "\n  {}", p.bold("S.M.A.R.T."));
            let _ = writeln!(
                out,
                "  {}",
                p.dim(&format!(
                    "{:<4}{:<9}{:<42}{}",
                    "ID", "Status", "Attribute Name", "Raw Value"
                ))
            );
            for a in attributes {
                let status = format!("{:<9}", a.status.label());
                let _ = writeln!(
                    out,
                    "  {:<4}{}{:<42}{}",
                    format!("{:02X}", a.id),
                    p.status(a.status, &status),
                    a.name,
                    a.display
                );
            }
            let mut lines = thermal_lines(log, identify.as_ref());
            lines.extend(error_log_lines(error_log.as_ref(), log.error_log_entries));
            for (label, value) in lines {
                let _ = writeln!(out, "  {label:>18} : {value}");
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error_log::tests::sample_error_log;
    use crate::model::{Enclosure, EnclosureLink, HealthReport, Interconnect};
    use crate::nvme::tests::{sample_identify, sample_log};
    use crate::nvme::{NvmeIdentify, NvmeSmartLog};
    use crate::{build_nvme_smart, Thresholds};

    fn sample_disk() -> Disk {
        let identify = NvmeIdentify::parse(&sample_identify()).unwrap();
        let log = NvmeSmartLog::parse(&sample_log()).unwrap();
        let (smart, health, features) = build_nvme_smart(
            "EXAMPLE SSD 1TB",
            Some(identify),
            log,
            Some(NvmeErrorLog::parse(&sample_error_log(), 64)),
            &Thresholds::SSD,
        );
        Disk {
            bsd_name: Some("disk0".into()),
            model: "EXAMPLE SSD 1TB".into(),
            firmware: Some("1.0.0".into()),
            serial: Some("TESTSERIAL0000000000".into()),
            vendor: None,
            size_bytes: Some(1_000_555_581_440),
            interconnect: Interconnect::AppleFabric,
            enclosure: None,
            internal: Some(true),
            solid_state: Some(true),
            protocol: Protocol::Nvme,
            features,
            standard: Some("NVM Express 1.4".into()),
            smart: Some(smart),
            health,
            smart_unavailable_reason: None,
        }
    }

    #[test]
    fn full_report_masks_serial_by_default() {
        let text = full(&[sample_disk()], &ReportOptions::default());
        assert!(text.contains("Serial Number : TE******************"));
        assert!(!text.contains("TESTSERIAL"));
        assert!(text.contains("Health Status : Good (97 %)"));
        assert!(text.contains("01  Good     Critical Warning"));
        assert!(!text.contains('\x1b'), "no ANSI codes without color");
    }

    #[test]
    fn reports_name_the_enclosure_and_its_link() {
        let mut disk = sample_disk();
        disk.interconnect = Interconnect::PciExpress;
        disk.internal = Some(false);
        let text = full(&[disk.clone()], &ReportOptions::default());
        assert!(text.contains("PCI Express (external)"));
        assert!(!text.contains("Enclosure"));

        disk.enclosure = Some(Enclosure {
            link: EnclosureLink::Usb4,
            vendor: Some("Acme".into()),
            model: Some("Box 1".into()),
        });
        let text = full(&[disk.clone()], &ReportOptions::default());
        assert!(text.contains("USB4 (external)"));
        assert!(text.contains("Acme Box 1"));
        let table = brief(&[disk], &ReportOptions::default());
        assert!(table.contains(" USB4 "));
    }

    #[test]
    fn full_report_can_show_serial_and_color() {
        let opts = ReportOptions {
            color: true,
            show_serial: true,
            serial_hint: None,
        };
        let text = full(&[sample_disk()], &opts);
        assert!(text.contains("TESTSERIAL0000000000"));
        assert!(text.contains("\x1b[1;32m"));
    }

    #[test]
    fn brief_report_has_one_line_per_disk() {
        let text = brief(&[sample_disk(), sample_disk()], &ReportOptions::default());
        assert_eq!(text.lines().count(), 3);
        assert!(text.lines().nth(1).unwrap().starts_with("disk0"));
    }

    #[test]
    fn unknown_health_has_no_percentage() {
        let mut d = sample_disk();
        d.health = HealthReport::unknown("no data");
        assert_eq!(health_text(&d), "Unknown");
    }

    #[test]
    fn full_report_lists_error_log() {
        let text = full(&[sample_disk()], &ReportOptions::default());
        assert!(text.contains("Error Log : 3 entries, 1 about stored data"));
        assert!(text.contains("#12 : Unrecovered Read Error (I/O queue, status 2/81h, LBA 123456)"));
        assert!(text.contains("#11 : Invalid Field in Command (Admin queue, status 0/02h)"));
    }

    #[test]
    fn error_log_summary_without_entries() {
        let empty = NvmeErrorLog::parse(&[], 64);
        assert_eq!(error_log_lines(Some(&empty), 0)[0].1, "empty");
        assert_eq!(
            error_log_lines(Some(&empty), 1_200)[0].1,
            "empty (1,200 logged over the drive's life)"
        );
        assert!(error_log_lines(None, 0)[0].1.starts_with("not available"));
    }

    #[test]
    fn long_error_logs_are_shortened() {
        let mut buf = Vec::new();
        for n in 1..=15u64 {
            let mut e = vec![0u8; 64];
            e[0..8].copy_from_slice(&n.to_le_bytes());
            buf.extend(e);
        }
        let lines = error_log_lines(Some(&NvmeErrorLog::parse(&buf, 64)), 15);
        assert_eq!(lines.len(), 12);
        assert_eq!(lines[1].0, "#15");
        assert_eq!(lines[11].1, "... and 5 older");
    }

    #[test]
    fn empty_report() {
        assert!(full(&[], &ReportOptions::default()).contains("No physical drives found."));
    }
}

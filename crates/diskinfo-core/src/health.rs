//! Health evaluation.
//!
//! The rules in this module are a port of CrystalDiskInfo's NVMe logic
//! (`CAtaSmart::CheckDiskStatus` in `AtaSmart.cpp` and the per-attribute icons in
//! `DiskInfoDlgUpdate.cpp`), Copyright (c) 2008-2023 hiyohiyo, MIT License.
//! See `docs/HEALTH_RULES.md` and `THIRD_PARTY_NOTICES.md`.

use crate::model::{HealthReport, HealthStatus};
use crate::nvme::{NvmeAttribute, NvmeSmartLog};

/// Thresholds a user may tune. Defaults match CrystalDiskInfo.
#[derive(Debug, Clone, Copy)]
pub struct Thresholds {
    /// Remaining life (percent) at or below which a drive is "Caution".
    /// CrystalDiskInfo setting `ThreasholdOfCautionFF`, default 10.
    pub life_caution_percent: u8,
    /// Temperature (°C) at or above which the temperature is "Bad".
    /// CrystalDiskInfo default: 60 °C for SSDs, 50 °C for HDDs.
    pub alarm_temperature_celsius: i32,
}

impl Thresholds {
    pub const SSD: Thresholds = Thresholds {
        life_caution_percent: 10,
        alarm_temperature_celsius: 60,
    };
    pub const HDD: Thresholds = Thresholds {
        life_caution_percent: 10,
        alarm_temperature_celsius: 50,
    };
}

impl Default for Thresholds {
    fn default() -> Self {
        Thresholds::SSD
    }
}

/// Virtual NVMe controllers report meaningless data; CrystalDiskInfo shows "Unknown".
fn is_virtual_model(model: &str) -> bool {
    ["Parallels", "VMware", "QEMU"]
        .iter()
        .any(|p| model.starts_with(p))
}

/// `true` when the drive reports a usable available-spare threshold.
/// Some drives report 0 or values above 100 (CrystalDiskInfo issues #99 / #186).
fn spare_threshold_valid(log: &NvmeSmartLog) -> bool {
    (1..=100).contains(&log.available_spare_threshold)
}

/// Temperature verdict: Bad at or above the alarm temperature, otherwise Good.
/// (CrystalDiskInfo has no intermediate "Caution" step for temperature.)
pub fn temperature_status(celsius: Option<i32>, t: &Thresholds) -> HealthStatus {
    match celsius {
        None => HealthStatus::Unknown,
        Some(c) if c >= t.alarm_temperature_celsius => HealthStatus::Bad,
        Some(_) => HealthStatus::Good,
    }
}

/// Overall NVMe health, following `CheckDiskStatus` step by step.
pub fn evaluate_nvme(model: &str, log: &NvmeSmartLog, t: &Thresholds) -> HealthReport {
    let temperature = log.temperature_celsius();
    let life = log.life_percent();
    let mut reasons = Vec::new();

    let status = if is_virtual_model(model) {
        reasons.push("virtual NVMe controller".to_string());
        HealthStatus::Unknown
    } else if log.critical_warning > 0 {
        for flag in log.critical_warning_flags() {
            reasons.push(format!("critical warning: {flag}"));
        }
        if reasons.is_empty() {
            reasons.push(format!("critical warning 0x{:02X}", log.critical_warning));
        }
        HealthStatus::Bad
    } else if spare_threshold_valid(log) && log.available_spare < log.available_spare_threshold {
        reasons.push(format!(
            "available spare {} % is below the threshold of {} %",
            log.available_spare, log.available_spare_threshold
        ));
        HealthStatus::Bad
    } else if spare_threshold_valid(log)
        && log.available_spare == log.available_spare_threshold
        && log.available_spare_threshold != 100
    {
        reasons.push(format!(
            "available spare has reached the threshold of {} %",
            log.available_spare_threshold
        ));
        HealthStatus::Caution
    } else if life <= t.life_caution_percent {
        reasons.push(format!(
            "remaining life {life} % is at or below {} %",
            t.life_caution_percent
        ));
        HealthStatus::Caution
    } else {
        HealthStatus::Good
    };

    HealthReport {
        status,
        life_percent: Some(life),
        temperature_celsius: temperature,
        temperature_status: temperature_status(temperature, t),
        reasons,
    }
}

/// Per-row status icons of the S.M.A.R.T. table (CrystalDiskInfo's NVMe list view).
pub fn annotate_nvme_attributes(
    model: &str,
    log: &NvmeSmartLog,
    attrs: &mut [NvmeAttribute],
    t: &Thresholds,
) {
    let virtual_model = is_virtual_model(model);
    for a in attrs.iter_mut() {
        a.status = if virtual_model {
            HealthStatus::Unknown
        } else {
            match a.id {
                0x01 if log.critical_warning != 0 => HealthStatus::Bad,
                0x02 => match log.temperature_celsius() {
                    Some(c) if c >= t.alarm_temperature_celsius => HealthStatus::Bad,
                    _ => HealthStatus::Good,
                },
                // Drives without a usable spare threshold (or reporting 0/0) are shown as good.
                0x03 if log.available_spare_threshold > 100 => HealthStatus::Good,
                0x03 if log.available_spare == 0 && log.available_spare_threshold == 0 => {
                    HealthStatus::Good
                }
                0x03 if log.available_spare < log.available_spare_threshold => HealthStatus::Bad,
                0x03 if log.available_spare == log.available_spare_threshold
                    && log.available_spare_threshold != 100 =>
                {
                    HealthStatus::Caution
                }
                0x05 if log.life_percent() <= t.life_caution_percent => HealthStatus::Caution,
                _ => HealthStatus::Good,
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nvme::{attributes, tests::sample_log};

    fn log_with(f: impl FnOnce(&mut Vec<u8>)) -> NvmeSmartLog {
        let mut b = sample_log();
        f(&mut b);
        NvmeSmartLog::parse(&b).unwrap()
    }

    const T: Thresholds = Thresholds::SSD;

    #[test]
    fn healthy_drive_is_good() {
        let r = evaluate_nvme("EXAMPLE", &log_with(|_| {}), &T);
        assert_eq!(r.status, HealthStatus::Good);
        assert_eq!(r.life_percent, Some(97));
        assert_eq!(r.temperature_celsius, Some(38));
        assert_eq!(r.temperature_status, HealthStatus::Good);
        assert!(r.reasons.is_empty());
    }

    #[test]
    fn critical_warning_is_bad() {
        let r = evaluate_nvme("EXAMPLE", &log_with(|b| b[0] = 0x04), &T);
        assert_eq!(r.status, HealthStatus::Bad);
        assert_eq!(r.reasons, vec!["critical warning: reliability degraded"]);
    }

    #[test]
    fn spare_below_threshold_is_bad() {
        let r = evaluate_nvme(
            "EXAMPLE",
            &log_with(|b| {
                b[3] = 5;
                b[4] = 10;
            }),
            &T,
        );
        assert_eq!(r.status, HealthStatus::Bad);
    }

    #[test]
    fn spare_at_threshold_is_caution() {
        let r = evaluate_nvme(
            "EXAMPLE",
            &log_with(|b| {
                b[3] = 10;
                b[4] = 10;
            }),
            &T,
        );
        assert_eq!(r.status, HealthStatus::Caution);
    }

    #[test]
    fn spare_at_threshold_of_100_is_not_caution() {
        let r = evaluate_nvme(
            "EXAMPLE",
            &log_with(|b| {
                b[3] = 100;
                b[4] = 100;
            }),
            &T,
        );
        assert_eq!(r.status, HealthStatus::Good);
    }

    #[test]
    fn invalid_spare_threshold_is_ignored() {
        let r = evaluate_nvme(
            "EXAMPLE",
            &log_with(|b| {
                b[3] = 0;
                b[4] = 0;
            }),
            &T,
        );
        assert_eq!(r.status, HealthStatus::Good);
        let r = evaluate_nvme(
            "EXAMPLE",
            &log_with(|b| {
                b[3] = 50;
                b[4] = 255;
            }),
            &T,
        );
        assert_eq!(r.status, HealthStatus::Good);
    }

    #[test]
    fn low_life_is_caution() {
        // 90 % used -> 10 % life, which is <= the default threshold of 10.
        let r = evaluate_nvme("EXAMPLE", &log_with(|b| b[5] = 90), &T);
        assert_eq!(r.status, HealthStatus::Caution);
        assert_eq!(r.life_percent, Some(10));
        let r = evaluate_nvme("EXAMPLE", &log_with(|b| b[5] = 89), &T);
        assert_eq!(r.status, HealthStatus::Good);
    }

    #[test]
    fn virtual_controllers_are_unknown() {
        let r = evaluate_nvme("VMware Virtual NVMe Disk", &log_with(|_| {}), &T);
        assert_eq!(r.status, HealthStatus::Unknown);
    }

    #[test]
    fn hot_drive_has_bad_temperature() {
        // 333 K = 60 °C, exactly the SSD alarm temperature.
        let r = evaluate_nvme(
            "EXAMPLE",
            &log_with(|b| b[1..3].copy_from_slice(&333u16.to_le_bytes())),
            &T,
        );
        assert_eq!(r.temperature_status, HealthStatus::Bad);
        // Temperature does not change the overall status, as in CrystalDiskInfo.
        assert_eq!(r.status, HealthStatus::Good);
    }

    #[test]
    fn missing_temperature_is_unknown() {
        assert_eq!(temperature_status(None, &T), HealthStatus::Unknown);
    }

    #[test]
    fn annotates_rows() {
        let log = log_with(|b| {
            b[0] = 1;
            b[5] = 95;
        });
        let mut attrs = attributes(&log);
        annotate_nvme_attributes("EXAMPLE", &log, &mut attrs, &T);
        assert_eq!(attrs[0].status, HealthStatus::Bad); // critical warning
        assert_eq!(attrs[4].status, HealthStatus::Caution); // percentage used
        assert_eq!(attrs[5].status, HealthStatus::Good);
    }
}

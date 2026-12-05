//! `diskinfo` — command-line disk health report for macOS.

use std::io::IsTerminal;
use std::process::ExitCode;

use clap::Parser;
use diskinfo_core::format::{bytes, thousands};
use diskinfo_core::{
    mask_serial, scan, Disk, HealthStatus, Protocol, ScanOptions, SmartData, Thresholds,
};

#[derive(Parser, Debug)]
#[command(
    name = "diskinfo",
    version,
    about = "Disk health (S.M.A.R.T.) report for macOS, inspired by CrystalDiskInfo",
    after_help = "Examples:\n  diskinfo              full report for every drive\n  diskinfo disk0        report for one drive\n  diskinfo --brief      one line per drive\n  diskinfo --json       machine-readable output\n\nSerial numbers are masked unless --show-serial is given, so reports can be shared safely."
)]
struct Args {
    /// Only show this drive (BSD name such as `disk0`, or just `0`).
    disk: Option<String>,

    /// One summary line per drive.
    #[arg(short, long, conflicts_with = "json")]
    brief: bool,

    /// Print JSON instead of text.
    #[arg(long)]
    json: bool,

    /// Show full serial numbers (masked by default).
    #[arg(long)]
    show_serial: bool,

    /// Also list disk images and devices without media (e.g. an empty card reader).
    #[arg(long)]
    all: bool,

    /// Temperature in °C at or above which the temperature is "Bad".
    #[arg(long, value_name = "CELSIUS", default_value_t = Thresholds::SSD.alarm_temperature_celsius)]
    alarm_temp: i32,

    /// Remaining life in percent at or below which health is "Caution".
    #[arg(long, value_name = "PERCENT", default_value_t = Thresholds::SSD.life_caution_percent)]
    life_caution: u8,

    /// Disable colored output (also honors the NO_COLOR environment variable).
    #[arg(long)]
    no_color: bool,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let opts = ScanOptions {
        include_virtual: args.all,
        thresholds: Thresholds {
            life_caution_percent: args.life_caution,
            alarm_temperature_celsius: args.alarm_temp,
        },
    };

    let mut disks = match scan(&opts) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("diskinfo: {e}");
            return ExitCode::from(2);
        }
    };

    if let Some(wanted) = &args.disk {
        let wanted = if wanted.starts_with("disk") {
            wanted.trim_start_matches("/dev/").to_string()
        } else {
            format!("disk{}", wanted.trim_start_matches("/dev/"))
        };
        disks.retain(|d| d.bsd_name.as_deref() == Some(wanted.as_str()));
        if disks.is_empty() {
            eprintln!("diskinfo: no physical drive named {wanted} (try `diskinfo --brief`)");
            return ExitCode::from(1);
        }
    }

    if !args.show_serial {
        disks.iter_mut().for_each(redact_serials);
    }

    let color =
        !args.no_color && std::env::var_os("NO_COLOR").is_none() && std::io::stdout().is_terminal();
    let painter = Painter { color };

    if args.json {
        match serde_json::to_string_pretty(&disks) {
            Ok(s) => println!("{s}"),
            Err(e) => {
                eprintln!("diskinfo: could not serialize JSON: {e}");
                return ExitCode::from(2);
            }
        }
    } else if args.brief {
        print_brief(&disks, &painter);
    } else {
        print_full(&disks, &painter, args.show_serial);
    }
    ExitCode::SUCCESS
}

fn redact_serials(disk: &mut Disk) {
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

fn health_text(disk: &Disk) -> String {
    match disk.health.life_percent {
        Some(life) if disk.health.status != HealthStatus::Unknown => {
            format!("{} ({life} %)", disk.health.status.label())
        }
        _ => disk.health.status.label().to_string(),
    }
}

fn temperature_text(disk: &Disk) -> String {
    match disk.health.temperature_celsius {
        Some(c) => format!("{c} °C"),
        None => "--".to_string(),
    }
}

fn print_brief(disks: &[Disk], p: &Painter) {
    println!(
        "{}",
        p.bold(&format!(
            "{:<8} {:<16} {:<7} {:<10} {:<14} MODEL",
            "DISK", "HEALTH", "TEMP", "SIZE", "INTERFACE"
        ))
    );
    for d in disks {
        let health = format!("{:<16}", health_text(d));
        let temp = format!("{:<7}", temperature_text(d));
        println!(
            "{:<8} {} {} {:<10} {:<14} {}",
            d.bsd_name.as_deref().unwrap_or("-"),
            p.status(d.health.status, &health),
            p.status(d.health.temperature_status, &temp),
            d.size_bytes.map(bytes).unwrap_or_else(|| "-".into()),
            d.interconnect.label(),
            d.model
        );
    }
}

fn print_full(disks: &[Disk], p: &Painter, show_serial: bool) {
    println!(
        "{}",
        p.bold(&format!(
            "DiskInfoMac {} - disk health report",
            env!("CARGO_PKG_VERSION")
        ))
    );
    if disks.is_empty() {
        println!("\nNo physical drives found.");
        return;
    }
    let rule = "-".repeat(78);
    for (i, d) in disks.iter().enumerate() {
        println!("\n{rule}");
        println!(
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
        println!("{rule}");

        let line = |label: &str, value: String| println!("  {label:>18} : {value}");
        line("Model", d.model.clone());
        line(
            "Firmware",
            d.firmware.clone().unwrap_or_else(|| "----".into()),
        );
        let serial = d.serial.clone().unwrap_or_else(|| "----".into());
        line(
            "Serial Number",
            if show_serial || d.serial.is_none() {
                serial
            } else {
                format!("{serial} {}", p.dim("(--show-serial to reveal)"))
            },
        );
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
        line(
            "Connection",
            format!("{}{location}", d.interconnect.label()),
        );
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
            attributes, log, ..
        }) = &d.smart
        {
            println!("\n  {}", p.bold("S.M.A.R.T."));
            println!(
                "  {}",
                p.dim(&format!(
                    "{:<4}{:<9}{:<42}{}",
                    "ID", "Status", "Attribute Name", "Raw Value"
                ))
            );
            for a in attributes {
                let status = format!("{:<9}", a.status.label());
                println!(
                    "  {:<4}{}{:<42}{}",
                    format!("{:02X}", a.id),
                    p.status(a.status, &status),
                    a.name,
                    a.display
                );
            }
            let sensors: Vec<String> = log
                .temperature_sensors_kelvin
                .iter()
                .enumerate()
                .filter_map(|(i, &k)| {
                    diskinfo_core::nvme::kelvin_to_celsius(k).map(|c| format!("#{} {c} °C", i + 1))
                })
                .collect();
            if !sensors.is_empty() {
                println!("\n  {:>18} : {}", "Temperature Sensors", sensors.join(", "));
            }
        }
    }
    println!();
}

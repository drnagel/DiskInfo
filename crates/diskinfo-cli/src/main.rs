//! `diskinfo` — command-line disk health report for macOS.

use std::io::IsTerminal;
use std::process::ExitCode;

use clap::Parser;
use diskinfo_core::report::{self, redact_serials, ReportOptions};
use diskinfo_core::{scan, ScanOptions, Thresholds};

#[derive(Parser, Debug)]
#[command(
    name = "diskinfo",
    version,
    about = "Disk health (S.M.A.R.T.) report for macOS, inspired by CrystalDiskInfo",
    after_help = "Examples:\n  diskinfo              full report for every drive\n  diskinfo disk0        report for one drive\n  diskinfo --brief      one line per drive\n  diskinfo --json       machine-readable output\n\nSerial numbers are masked unless --show-serial is given, so reports can be shared safely."
)]
struct Args {
    /// Only show this drive (BSD name such as `disk0`, `/dev/disk0`, or just `0`).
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

/// Accepts `disk0`, `/dev/disk0`, `/dev/rdisk0` or `0`.
fn normalize_disk_name(input: &str) -> String {
    let name = input.trim_start_matches("/dev/");
    let name = name.strip_prefix('r').unwrap_or(name);
    if name.starts_with("disk") {
        name.to_string()
    } else {
        format!("disk{name}")
    }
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
        let wanted = normalize_disk_name(wanted);
        disks.retain(|d| d.bsd_name.as_deref() == Some(wanted.as_str()));
        if disks.is_empty() {
            eprintln!("diskinfo: no physical drive named {wanted} (try `diskinfo --brief`)");
            return ExitCode::from(1);
        }
    }

    if args.json {
        if !args.show_serial {
            disks.iter_mut().for_each(redact_serials);
        }
        match serde_json::to_string_pretty(&disks) {
            Ok(s) => println!("{s}"),
            Err(e) => {
                eprintln!("diskinfo: could not serialize JSON: {e}");
                return ExitCode::from(2);
            }
        }
        return ExitCode::SUCCESS;
    }

    let report_opts = ReportOptions {
        color: !args.no_color
            && std::env::var_os("NO_COLOR").is_none()
            && std::io::stdout().is_terminal(),
        show_serial: args.show_serial,
        serial_hint: Some("(--show-serial to reveal)".into()),
    };
    if args.brief {
        print!("{}", report::brief(&disks, &report_opts));
    } else {
        println!("{}", report::full(&disks, &report_opts));
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::normalize_disk_name;

    #[test]
    fn normalizes_disk_names() {
        assert_eq!(normalize_disk_name("disk0"), "disk0");
        assert_eq!(normalize_disk_name("0"), "disk0");
        assert_eq!(normalize_disk_name("/dev/disk6"), "disk6");
        assert_eq!(normalize_disk_name("/dev/rdisk6"), "disk6");
        assert_eq!(normalize_disk_name("12"), "disk12");
    }
}

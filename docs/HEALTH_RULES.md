# Health rules

DiskInfo rates each drive the way CrystalDiskInfo does on Windows, so that a drive shown
as "Good" or "Caution" there is rated the same here. The one deliberate difference is for
Apple SSDs, explained [below](#apple-ssds). This page documents the exact rules and where
they come from. The implementation is in `crates/diskinfo-core/src/health.rs`, and every rule
below has a unit test there.

## Inputs (NVMe SMART / Health Information log, page 02h)

| Field | Offset | Used for |
|---|---|---|
| Critical Warning | byte 0 | Bad if any bit is set |
| Composite Temperature | bytes 1-2 (Kelvin) | Temperature status |
| Available Spare | byte 3 (%) | Compared with the threshold |
| Available Spare Threshold | byte 4 (%) | Compared with the spare |
| Percentage Used | byte 5 (%) | Remaining life = `max(0, 100 - Percentage Used)` |

## Overall health status

Evaluated top to bottom; the first rule that matches wins.

| # | Condition | Status | Why |
|---|---|---|---|
| 1 | Model starts with `Parallels`, `VMware` or `QEMU` | Unknown | Virtual controllers report made-up values (CrystalDiskInfo issue #99) |
| 2 | `Critical Warning != 0` | Bad | The drive itself reports a critical condition |
| 3 | Threshold is valid (1-100) and `Spare < Threshold` | Bad | Spare capacity exhausted |
| 4 | Threshold is valid, `Spare == Threshold` and `Threshold != 100` | Caution | The next spare block used will trip the critical warning |

Rules 3 and 4 are skipped for Apple SSDs; see [Apple SSDs](#apple-ssds).
| 5 | `Remaining life <= 10 %` | Caution | Rated endurance almost used up |
| 6 | otherwise | Good | |

A threshold of 0 or above 100 means the drive does not report a usable threshold, so rules
3 and 4 are skipped (CrystalDiskInfo issues #99 and #186).

The percentage shown next to the status ("Good (97 %)") is the remaining life.

### How this works on Windows

In CrystalDiskInfo on Windows, the percentage next to "Good" is the **remaining life**
(`100 - Percentage Used`). A drive only becomes "Caution" because of wear when that number
reaches the life threshold, **10 % by default**. A drive at 80 %, 50 % or even 20 % life is
still "Good", because it is working normally and has simply used part of its rated
endurance. DiskInfo uses the same rule and the same default (rule 5).

The other way an NVMe drive becomes "Caution" in CrystalDiskInfo is rule 4: its spare
capacity has reached the threshold set by the manufacturer. On typical drives this cannot
happen early. For example, a Samsung 990 reports spare 100 % with a threshold of 10 %, so it
would need to use up 90 % of its spare blocks first.

### Apple SSDs

Apple's internal SSDs (PCI vendor ID `0x106B`) report an *Available Spare Threshold* of
**99 %**. When an Apple drive uses its very first spare block, often in its first weeks, the
spare drops from 100 % to 99 % and matches the threshold. CrystalDiskInfo, if it could read
such a drive (for example under Boot Camp), would then show **Caution** with 100 % life
remaining, and **Bad** at 98 %. That is a false alarm caused by Apple's unusual threshold,
not a sign of a failing drive.

For Apple SSDs, DiskInfo therefore skips rules 3 and 4 and relies on the drive's own
judgement instead. The NVMe specification requires every drive to set bit 0 of the
*Critical Warning* field when its available spare falls below its threshold. If an Apple
drive ever does that, rule 2 rates it **Bad**. Everything else stays the same for Apple
drives: life ≤ 10 % is still Caution, and temperature uses the same alarm.

In the S.M.A.R.T. table, the *Available Spare* row of an Apple SSD is Good unless that
warning bit is set. Drives from all other vendors keep CrystalDiskInfo's rules unchanged.

## Temperature status

| Condition | Status |
|---|---|
| No reading (0 K or > 200 °C) | Unknown |
| `°C >= alarm temperature` | Bad |
| otherwise | Good |

The alarm temperature defaults to **60 °C** for SSDs (CrystalDiskInfo also uses 50 °C for
HDDs). Change it with `--alarm-temp`. As in CrystalDiskInfo, temperature does not change the
overall health status.

## S.M.A.R.T. table row status

| ID | Row | Rule |
|---|---|---|
| 01 | Critical Warning | Bad if not 0 |
| 02 | Composite Temperature | Bad at or above the alarm temperature |
| 03 | Available Spare | Good if threshold > 100 or spare = threshold = 0; Bad if below threshold; Caution if equal (threshold ≠ 100). Apple SSDs: Bad only if Critical Warning bit 0 is set |
| 05 | Percentage Used | Caution if remaining life ≤ the life threshold |
| others | | Good (informational) |

## Thermal data (informational)

These values are shown in the app's Thermal view and the CLI report. They do **not** change
the health or temperature status.

| Field | Source | Meaning |
|---|---|---|
| Temperature sensors 1-8 | log 02h, bytes 200-215 | Extra sensors (controller, NAND…); 0 = not present |
| Warning / critical temperature | Identify, bytes 266-269 (WCTEMP / CCTEMP) | Limits set by the manufacturer |
| Time above warning / critical | log 02h, bytes 192-199 | Minutes spent above those limits |
| Thermal throttling level 1 / 2 | log 02h, bytes 216-231 | Times and seconds the drive slowed itself to cool down |

## Error log (informational)

The app's Errors view, the CLI report and the JSON list the drive's Error Information log
(log 01h). It does **not** change the health status, as in CrystalDiskInfo: real damage already
shows up in the critical-warning bits and in attribute 0E (media errors).

Most entries are harmless. Operating systems ask drives for optional features, and each refusal
is logged, typically as "Invalid Field in Command". The app marks these gray. Entries about
stored data (status type 2, codes 80h-84h: write fault, unrecovered read error, end-to-end check
errors) are marked yellow and counted as "about stored data" in the CLI report.

| Field | Source (offset in the 64-byte entry) | Meaning |
|---|---|---|
| Number | bytes 0-7 | Counts every error over the life of the drive; 0 = unused slot |
| Command | bytes 8-9 (queue) | Queue 0 is management, the others carry reads and writes |
| Status | bytes 12-13, without bit 0 | Status type and code of the NVMe specification |
| Block | bytes 16-23 | First affected LBA, shown only for errors about a block |

Entries have no date, and a drive may drop them (for example when it loses power) while the
lifetime counter, attribute 0F, keeps its value.

## Defaults and options

| Setting | Default | CLI option | CrystalDiskInfo setting |
|---|---|---|---|
| Life caution threshold | 10 % | `--life-caution` | `ThreasholdOfCautionFF` |
| Alarm temperature (SSD) | 60 °C | `--alarm-temp` | `AlarmTemperature` |

## Source references

From <https://github.com/hiyohiyo/CrystalDiskInfo> (MIT License):

* `AtaSmart.cpp` — `CAtaSmart::CheckDiskStatus` (overall status) and the NVMe life calculation
* `DiskInfoDlgUpdate.cpp` — status icons of the NVMe attribute list
* `DiskInfoDlgInit.cpp` — default thresholds and `GetTemperatureClass`

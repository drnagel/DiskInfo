# Health rules

DiskInfoMac rates each drive the way CrystalDiskInfo does, so that a drive shown as
"Caution" on Windows is also "Caution" here. This page documents the exact rules and where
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
| 5 | `Remaining life <= 10 %` | Caution | Rated endurance almost used up |
| 6 | otherwise | Good | |

A threshold of 0 or above 100 means the drive does not report a usable threshold, so rules
3 and 4 are skipped (CrystalDiskInfo issues #99 and #186).

The percentage shown next to the status ("Good (97 %)") is the remaining life.

### Notes for Apple SSDs

Apple's internal SSDs report an *Available Spare Threshold* of **99 %**, while most other
drives use about 10 %. Because of rule 4, an Apple SSD whose spare has dropped from 100 % to
99 % is rated **Caution**, even when its life is still at 100 %. CrystalDiskInfo behaves the
same way. The spare really is at the threshold the manufacturer set, but compared with other
brands this warning comes very early. DiskInfoMac keeps CrystalDiskInfo's behavior for now
and explains the reason in the report.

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
| 03 | Available Spare | Good if threshold > 100 or spare = threshold = 0; Bad if below threshold; Caution if equal (threshold ≠ 100) |
| 05 | Percentage Used | Caution if remaining life ≤ the life threshold |
| others | | Good (informational) |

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

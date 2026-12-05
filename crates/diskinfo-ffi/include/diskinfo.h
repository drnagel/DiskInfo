/*
 * diskinfo.h - C interface to the DiskInfoMac Rust core (crates/diskinfo-ffi).
 *
 * The core returns one JSON document per scan:
 *
 *   { "schema_version": 1, "core_version": "x.y.z", "disks": [ ... ] }
 *   { "schema_version": 1, "core_version": "x.y.z", "error": "message" }
 *
 * Each element of "disks" is the serde serialization of diskinfo_core::Disk
 * (the same objects that `diskinfo --json` prints).
 */
#ifndef DISKINFO_H
#define DISKINFO_H

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/*
 * Scans all drives and returns a UTF-8 JSON document (never NULL).
 * alarm_temperature_celsius <= 0 and life_caution_percent == 0 select the
 * CrystalDiskInfo defaults (60 C and 10 %).
 * Release the result with diskinfo_string_free().
 */
char *diskinfo_scan_json(bool include_virtual,
                         int32_t alarm_temperature_celsius,
                         uint8_t life_caution_percent);

/* Frees a string returned by diskinfo_scan_json(). NULL is allowed. */
void diskinfo_string_free(char *s);

/* Version of the Rust core. Static string: do not free. */
const char *diskinfo_core_version(void);

#ifdef __cplusplus
}
#endif

#endif /* DISKINFO_H */

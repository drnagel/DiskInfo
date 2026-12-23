//! Parsing of the NVMe **Error Information log page** (Log Identifier 01h).
//!
//! The page is a list of 64-byte entries, one per command the drive completed with an
//! error. The drive keeps a limited number of them (Identify Controller byte 262, ELPE)
//! and drops the oldest. Entries carry no date, only an ever-growing error number.
//!
//! Most entries on a healthy drive are harmless: operating systems probe for optional
//! features, and each "no" is logged as "Invalid Field in Command" or similar. The ones
//! that point at the drive itself are flagged with [`NvmeErrorEntry::is_media_error`].
//!
//! Like [`crate::nvme`], this module is pure Rust with no platform dependencies.

use serde::Serialize;

pub const ERROR_ENTRY_LEN: usize = 64;

/// Most entries requested from a drive. A drive may keep up to 256; the newest 64 (4 KiB,
/// the size of one memory page) are plenty to diagnose a problem.
pub const MAX_ERROR_ENTRIES: usize = 64;

/// One decoded entry of the Error Information log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NvmeErrorEntry {
    /// Unique number of this error over the life of the drive (1 = first ever).
    pub error_count: u64,
    /// Submission queue of the failed command: 0 is the admin queue, others carry I/O.
    pub queue_id: u16,
    /// Identifier of the failed command; FFFFh when the error belongs to no command.
    pub command_id: u16,
    /// Status Code Type: 0 generic, 1 command specific, 2 media, 3 path, 7 vendor specific.
    pub status_code_type: u8,
    pub status_code: u8,
    /// Name of the status in the NVMe specification, or a generic description.
    pub description: &'static str,
    /// The drive failed to store or return data correctly (as opposed to refusing a command).
    pub is_media_error: bool,
    /// First block affected. Only given for errors about a block address, because the field
    /// has no meaning for the rest.
    pub lba: Option<u64>,
    pub namespace_id: u32,
}

/// The Error Information log of one drive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NvmeErrorLog {
    /// How many entries the drive can keep.
    pub capacity: u16,
    /// Valid entries, newest first (at most [`MAX_ERROR_ENTRIES`]).
    pub entries: Vec<NvmeErrorEntry>,
}

impl NvmeErrorLog {
    /// Decodes as many whole entries as `buf` holds. Unused slots (error count 0) are skipped.
    pub fn parse(buf: &[u8], capacity: u16) -> Self {
        let mut entries: Vec<_> = buf
            .chunks_exact(ERROR_ENTRY_LEN)
            .filter_map(NvmeErrorEntry::parse)
            .collect();
        // The specification asks for newest first; sorting covers drives that do not comply.
        entries.sort_by_key(|e| std::cmp::Reverse(e.error_count));
        NvmeErrorLog { capacity, entries }
    }

    pub fn media_error_count(&self) -> usize {
        self.entries.iter().filter(|e| e.is_media_error).count()
    }
}

impl NvmeErrorEntry {
    fn parse(b: &[u8]) -> Option<Self> {
        let u16_at = |off: usize| u16::from_le_bytes([b[off], b[off + 1]]);
        let u64_at = |off: usize| u64::from_le_bytes(b[off..off + 8].try_into().expect("length"));

        let error_count = u64_at(0);
        if error_count == 0 {
            return None;
        }
        // Bit 0 is the phase tag; the status itself starts at bit 1.
        let status = u16_at(12) >> 1;
        let status_code = (status & 0xFF) as u8;
        let status_code_type = ((status >> 8) & 0x7) as u8;
        let about_a_block = status_code_type == 2 || (status_code_type == 0 && status_code == 0x80);
        Some(NvmeErrorEntry {
            error_count,
            queue_id: u16_at(8),
            command_id: u16_at(10),
            status_code_type,
            status_code,
            description: describe_status(status_code_type, status_code),
            is_media_error: status_code_type == 2 && (0x80..=0x84).contains(&status_code),
            lba: about_a_block.then(|| u64_at(16)),
            namespace_id: u32::from_le_bytes(b[24..28].try_into().expect("length")),
        })
    }

    /// "Admin" for the management queue, "I/O" for the queues that read and write data.
    pub fn queue_label(&self) -> &'static str {
        if self.queue_id == 0 {
            "Admin"
        } else {
            "I/O"
        }
    }
}

/// Status names from the NVM Express Base and NVM Command Set specifications. Fabrics-only
/// and rarely seen codes fall back to the name of their type.
fn describe_status(code_type: u8, code: u8) -> &'static str {
    match (code_type, code) {
        (0, 0x00) => "Successful Completion",
        (0, 0x01) => "Invalid Command Opcode",
        (0, 0x02) => "Invalid Field in Command",
        (0, 0x03) => "Command ID Conflict",
        (0, 0x04) => "Data Transfer Error",
        (0, 0x05) => "Aborted due to Power Loss Notification",
        (0, 0x06) => "Internal Error",
        (0, 0x07) => "Command Abort Requested",
        (0, 0x08) => "Aborted due to Queue Deletion",
        (0, 0x0B) => "Invalid Namespace or Format",
        (0, 0x0C) => "Command Sequence Error",
        (0, 0x13) => "Invalid PRP Offset",
        (0, 0x15) => "Operation Denied",
        (0, 0x1C) => "Sanitize Failed",
        (0, 0x1D) => "Sanitize in Progress",
        (0, 0x20) => "Namespace is Write Protected",
        (0, 0x21) => "Command Interrupted",
        (0, 0x80) => "LBA Out of Range",
        (0, 0x81) => "Capacity Exceeded",
        (0, 0x82) => "Namespace Not Ready",
        (0, 0x84) => "Format in Progress",
        (0, _) => "Generic command error",
        (1, 0x01) => "Invalid Queue Identifier",
        (1, 0x02) => "Invalid Queue Size",
        (1, 0x05) => "Asynchronous Event Request Limit Exceeded",
        (1, 0x06) => "Invalid Firmware Slot",
        (1, 0x07) => "Invalid Firmware Image",
        (1, 0x09) => "Invalid Log Page",
        (1, 0x0A) => "Invalid Format",
        (1, 0x0D) => "Feature Not Saveable",
        (1, 0x0E) => "Feature Not Changeable",
        (1, 0x0F) => "Feature Not Namespace Specific",
        (1, 0x82) => "Attempted Write to Read Only Range",
        (1, _) => "Command specific error",
        (2, 0x80) => "Write Fault",
        (2, 0x81) => "Unrecovered Read Error",
        (2, 0x82) => "End-to-end Guard Check Error",
        (2, 0x83) => "End-to-end Application Tag Check Error",
        (2, 0x84) => "End-to-end Reference Tag Check Error",
        (2, 0x85) => "Compare Failure",
        (2, 0x86) => "Access Denied",
        (2, 0x87) => "Deallocated or Unwritten Block",
        (2, _) => "Media or data integrity error",
        (3, _) => "Path related error",
        (7, _) => "Vendor specific error",
        _ => "Unknown error",
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A synthetic entry; `status` is the 15-bit status without the phase tag.
    fn entry(count: u64, queue: u16, status: u16, lba: u64) -> Vec<u8> {
        let mut b = vec![0u8; ERROR_ENTRY_LEN];
        b[0..8].copy_from_slice(&count.to_le_bytes());
        b[8..10].copy_from_slice(&queue.to_le_bytes());
        b[10..12].copy_from_slice(&7u16.to_le_bytes());
        b[12..14].copy_from_slice(&((status << 1) | 1).to_le_bytes());
        b[16..24].copy_from_slice(&lba.to_le_bytes());
        b[24..28].copy_from_slice(&1u32.to_le_bytes());
        b
    }

    /// Two harmless refusals and one unrecovered read, out of order, plus an unused slot.
    pub fn sample_error_log() -> Vec<u8> {
        [
            entry(11, 0, 0x0002, 99),
            entry(12, 3, 0x4281, 123_456), // "do not retry" bit set as well
            entry(10, 0, 0x0109, 0),
            vec![0u8; ERROR_ENTRY_LEN],
        ]
        .concat()
    }

    #[test]
    fn parses_entries_newest_first_and_skips_unused_slots() {
        let log = NvmeErrorLog::parse(&sample_error_log(), 64);
        let counts: Vec<u64> = log.entries.iter().map(|e| e.error_count).collect();
        assert_eq!(counts, vec![12, 11, 10]);
        assert_eq!(log.capacity, 64);
        assert_eq!(log.media_error_count(), 1);
    }

    #[test]
    fn decodes_media_error() {
        let log = NvmeErrorLog::parse(&sample_error_log(), 64);
        let e = &log.entries[0];
        assert_eq!((e.status_code_type, e.status_code), (2, 0x81));
        assert_eq!(e.description, "Unrecovered Read Error");
        assert!(e.is_media_error);
        assert_eq!(e.lba, Some(123_456));
        assert_eq!(e.queue_label(), "I/O");
        assert_eq!(e.command_id, 7);
        assert_eq!(e.namespace_id, 1);
    }

    #[test]
    fn refused_commands_are_not_media_errors_and_have_no_lba() {
        let log = NvmeErrorLog::parse(&sample_error_log(), 64);
        assert_eq!(log.entries[1].description, "Invalid Field in Command");
        assert_eq!(log.entries[2].description, "Invalid Log Page");
        for e in &log.entries[1..] {
            assert!(!e.is_media_error);
            assert_eq!(e.lba, None);
            assert_eq!(e.queue_label(), "Admin");
        }
    }

    #[test]
    fn empty_and_partial_buffers_are_fine() {
        assert!(NvmeErrorLog::parse(&[], 1).entries.is_empty());
        assert!(NvmeErrorLog::parse(&[0xFF; 63], 1).entries.is_empty());
        assert!(NvmeErrorLog::parse(&[0; 4096], 64).entries.is_empty());
    }

    #[test]
    fn unknown_codes_fall_back_to_their_type() {
        assert_eq!(describe_status(2, 0xEE), "Media or data integrity error");
        assert_eq!(describe_status(7, 0x01), "Vendor specific error");
        assert_eq!(describe_status(5, 0x01), "Unknown error");
    }
}

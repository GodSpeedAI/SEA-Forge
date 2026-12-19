//! Ledger files already parsed by this process.
//!
//! Every authority decision reads its stream several times, and a stream only grows. Parsing it from the start
//! each time made one decision cost as much as the whole history before it. A read here still takes the whole
//! file from disk and compares it with the bytes parsed before, so it returns exactly what the file holds now,
//! an edit in place included. Only the parsing of lines already parsed is saved.

use crate::types::{parse_entry_lines, LedgerEntry};
use sea_forge_core::errors::ForgeError;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, PoisonError},
};

/// Streams kept at once. The one read longest ago makes room for a new one.
const KEPT_STREAMS: usize = 32;

#[derive(Default)]
struct Parsed {
    /// Whole lines only: an unfinished last line is parsed again on each read.
    bytes: Vec<u8>,
    entries: Arc<Vec<LedgerEntry>>,
}

type Slot = Arc<Mutex<Parsed>>;
static STREAMS: Mutex<Vec<(PathBuf, Slot)>> = Mutex::new(Vec::new());

fn slot(path: &Path) -> Slot {
    let mut streams = STREAMS.lock().unwrap_or_else(PoisonError::into_inner);
    let found = streams.iter().position(|(kept, _)| kept == path);
    let entry = match found {
        Some(at) => streams.remove(at),
        None => {
            if streams.len() == KEPT_STREAMS {
                streams.remove(0);
            }
            (path.to_path_buf(), Slot::default())
        }
    };
    let slot = entry.1.clone();
    streams.push(entry);
    slot
}

/// All entries of the stream file at `path`. The caller holds the stream lock, as for any read of the file.
pub(crate) fn read_entries(path: &Path) -> Result<Arc<Vec<LedgerEntry>>, ForgeError> {
    let slot = slot(path);
    let mut parsed = slot.lock().unwrap_or_else(PoisonError::into_inner);
    let mut bytes = fs::read(path).map_err(|e| ForgeError::io("read entries", e))?;
    if !bytes.starts_with(&parsed.bytes) {
        *parsed = Parsed::default();
    }
    let whole = bytes
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map_or(0, |at| at + 1);
    let added = parse_entry_lines(&bytes[parsed.bytes.len()..whole])?;
    let unfinished = parse_entry_lines(&bytes[whole..])?;
    bytes.truncate(whole);
    if !added.is_empty() {
        // Copies the list only while another caller still holds the one from before.
        Arc::make_mut(&mut parsed.entries).extend(added);
    }
    parsed.bytes = bytes;
    let mut entries = parsed.entries.clone();
    if !unfinished.is_empty() {
        Arc::make_mut(&mut entries).extend(unfinished);
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::LedgerStream;
    use serde_json::json;
    use std::{io::Write, path::PathBuf};

    fn stream(root: &Path, entries: u64) -> (LedgerStream, PathBuf) {
        let stream = LedgerStream::open(root, "parsed", "test").unwrap();
        for n in 0..entries {
            stream
                .append("note", vec![], json!({ "n": n }), vec![])
                .unwrap();
        }
        let path = stream.entries_path();
        (stream, path)
    }
    fn numbers(stream: &LedgerStream) -> Vec<u64> {
        let entries = stream.read_entries().unwrap();
        entries
            .iter()
            .map(|e| e.payload["n"].as_u64().unwrap())
            .collect()
    }

    #[test]
    fn every_read_says_what_the_file_holds_now() {
        let root = tempfile::tempdir().unwrap();
        let (stream, path) = stream(root.path(), 3);
        assert_eq!(numbers(&stream), [0, 1, 2]);
        let original = fs::read_to_string(&path).unwrap();

        // Same length, same last line: only the bytes of an early row differ.
        fs::write(&path, original.replacen("{\"n\":0}", "{\"n\":7}", 1)).unwrap();
        assert_eq!(numbers(&stream), [7, 1, 2]);
        assert!(stream.verify().is_err());

        // Rows taken away, then rows another process added.
        let two: String = original.split_inclusive('\n').take(2).collect();
        fs::write(&path, &two).unwrap();
        assert_eq!(numbers(&stream), [0, 1]);
        fs::write(&path, &original).unwrap();
        assert_eq!(numbers(&stream), [0, 1, 2]);
        assert!(stream.verify().is_ok());
    }

    #[test]
    fn a_damaged_row_is_an_error_on_every_read_until_it_is_mended() {
        let root = tempfile::tempdir().unwrap();
        let (stream, path) = stream(root.path(), 2);
        assert_eq!(numbers(&stream), [0, 1]);
        let original = fs::read(&path).unwrap();
        let mut file = fs::OpenOptions::new().append(true).open(&path).unwrap();
        file.write_all(b"{\"torn\":").unwrap();
        for _ in 0..2 {
            assert!(stream.read_entries().is_err());
        }
        file.write_all(b"1}\n").unwrap();
        for _ in 0..2 {
            assert!(stream.read_entries().is_err());
        }
        fs::write(&path, &original).unwrap();
        assert_eq!(numbers(&stream), [0, 1]);
    }

    #[test]
    fn a_list_already_handed_out_does_not_change() {
        let root = tempfile::tempdir().unwrap();
        let (stream, _) = stream(root.path(), 1);
        let before = stream.read_entries().unwrap();
        stream
            .append("note", vec![], json!({ "n": 9 }), vec![])
            .unwrap();
        assert_eq!(before.len(), 1);
        assert_eq!(numbers(&stream), [0, 9]);
    }

    #[test]
    fn only_so_many_streams_are_kept() {
        let root = tempfile::tempdir().unwrap();
        let (stream, _) = stream(root.path(), 1);
        for n in 0..KEPT_STREAMS * 2 {
            slot(&root.path().join(n.to_string()));
        }
        assert!(STREAMS.lock().unwrap().len() <= KEPT_STREAMS);
        assert_eq!(numbers(&stream), [0]);
    }
}

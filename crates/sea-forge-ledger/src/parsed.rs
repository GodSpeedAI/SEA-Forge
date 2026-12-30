//! Ledger files already parsed, and checked, by this process.
//!
//! Every authority decision reads its stream several times, and a stream only grows. Parsing and hashing it from
//! the start each time made one decision cost as much as the whole history before it.
//!
//! A checked read still takes the whole file from disk and compares it with the bytes seen before, so it judges
//! exactly what the file holds now, an edit in place included: the first byte that differs makes every line new
//! again. Only work on lines that are the same bytes is saved.
//!
//! A plain read proves nothing about its lines. It skips even the comparison while the system says that the file has
//! not changed since the last one, for `COMPARED_FOR` at most: a server that is asked for its open approvals every
//! two seconds would otherwise read its whole history each time. A write by anyone else changes what the system says.

use crate::types::{parse_entry_lines, EntryChain, LedgerEntry, MmrState};
use sea_forge_core::errors::ForgeError;
use std::{
    collections::HashMap,
    fs::File,
    io::{self, Read, Seek},
    ops::Deref,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, PoisonError},
    time::{Duration, Instant},
};

/// The entries of a stream in order, and where each idempotency key and subject ref is. Lookups by key or
/// subject do not grow with the stream, so no caller searches the history to answer what is true now.
#[derive(Debug, Default, Clone)]
pub struct Entries {
    list: Vec<LedgerEntry>,
    by_key: HashMap<String, Vec<usize>>,
    by_subject: HashMap<String, Vec<usize>>,
}

impl Entries {
    /// The entries with this idempotency key, oldest first. Records of different kinds may share one.
    pub fn with_key<'e>(&'e self, key: &str) -> impl Iterator<Item = &'e LedgerEntry> + 'e {
        let places = self.by_key.get(key).map_or(&[][..], Vec::as_slice);
        places.iter().map(|at| &self.list[*at])
    }

    /// The first entry of this kind with this idempotency key.
    pub fn of_kind<'e>(&'e self, record_kind: &str, key: &str) -> Option<&'e LedgerEntry> {
        self.with_key(key).find(|e| e.record_kind == record_kind)
    }

    /// The entries referencing this subject, oldest first, without repeating an entry that names it twice.
    pub fn with_subject<'e>(&'e self, subject: &str) -> impl Iterator<Item = &'e LedgerEntry> + 'e {
        let places = self.by_subject.get(subject).map_or(&[][..], Vec::as_slice);
        places.iter().map(|at| &self.list[*at])
    }
}

impl Extend<LedgerEntry> for Entries {
    fn extend<I: IntoIterator<Item = LedgerEntry>>(&mut self, entries: I) {
        for entry in entries {
            let idx = self.list.len();
            if let Some(key) = &entry.idempotency_key {
                self.by_key.entry(key.clone()).or_default().push(idx);
            }
            for subject in &entry.subject_refs {
                let places = self.by_subject.entry(subject.clone()).or_default();
                if places.last() != Some(&idx) {
                    places.push(idx);
                }
            }
            self.list.push(entry);
        }
    }
}

impl From<Vec<LedgerEntry>> for Entries {
    fn from(list: Vec<LedgerEntry>) -> Self {
        let mut entries = Self::default();
        entries.extend(list);
        entries
    }
}

impl Deref for Entries {
    type Target = [LedgerEntry];
    fn deref(&self) -> &[LedgerEntry] {
        &self.list
    }
}

impl<'e> IntoIterator for &'e Entries {
    type Item = &'e LedgerEntry;
    type IntoIter = std::slice::Iter<'e, LedgerEntry>;
    fn into_iter(self) -> Self::IntoIter {
        self.list.iter()
    }
}

/// Streams kept at once. One-shot small streams make room before a large hot stream is evicted.
const KEPT_STREAMS: usize = 32;

/// Streams at or below this serialized size are preferred for eviction when the cache is full, so many
/// one-shot admission streams cannot evict a large hot authority stream and force a full re-parse.
const SMALL_STREAM_BYTES: usize = 16 * 1024;

/// How long plain reads may rely on the last comparison of the whole file.
const COMPARED_FOR: Duration = Duration::from_secs(10);

/// Which file this is, its size, and when it was last changed. A program cannot set the change time (ctime).
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Stamp {
    file: (u64, u64),
    size: u64,
    changed: [(i64, i64); 2],
}

/// `None` where the system has no change time: every read compares there.
#[cfg(unix)]
pub(crate) fn stamp(file: &File) -> Option<Stamp> {
    use std::os::unix::fs::MetadataExt;
    let meta = file.metadata().ok()?;
    Some(Stamp {
        file: (meta.dev(), meta.ino()),
        size: meta.size(),
        changed: [
            (meta.mtime(), meta.mtime_nsec()),
            (meta.ctime(), meta.ctime_nsec()),
        ],
    })
}
#[cfg(not(unix))]
pub(crate) fn stamp(_: &File) -> Option<Stamp> {
    None
}

#[derive(Default)]
struct Parsed {
    /// Whole lines only: an unfinished last line is parsed again on each read.
    bytes: Vec<u8>,
    entries: Arc<Entries>,
    /// What was checked of `entries`, when a reader asked for checked entries.
    chain: EntryChain,
    /// The file that holds exactly `bytes`, and when all of it was last compared.
    known: Option<(Stamp, Instant)>,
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
                let evict = streams
                    .iter()
                    .position(|(_, slot)| {
                        slot.try_lock()
                            .is_ok_and(|p| p.bytes.len() <= SMALL_STREAM_BYTES)
                    })
                    .unwrap_or(0);
                streams.remove(evict);
            }
            (path.to_path_buf(), Slot::default())
        }
    };
    let slot = entry.1.clone();
    streams.push(entry);
    slot
}

/// All entries of the stream file at `path`. The caller holds the stream lock, as for any read of the file.
pub(crate) fn read_entries(path: &Path) -> Result<Arc<Entries>, ForgeError> {
    let slot = slot(path);
    let mut parsed = slot.lock().unwrap_or_else(PoisonError::into_inner);
    parsed.current(path)
}

/// The last entry, with its line as the file holds it now and not as it was last read: an append builds on it.
pub(crate) fn last_entry(path: &Path) -> Result<Option<LedgerEntry>, ForgeError> {
    let failed = |e| ForgeError::io("read last entry", e);
    // One look-up for both steps: a stream pushed out between two would leave no line here to compare.
    let slot = slot(path);
    let mut parsed = slot.lock().unwrap_or_else(PoisonError::into_inner);
    let entries = parsed.current(path)?;
    let rows = parsed.bytes.strip_suffix(b"\n").unwrap_or_default();
    let start = rows.iter().rposition(|byte| *byte == b'\n');
    let line = &parsed.bytes[start.map_or(0, |at| at + 1)..];
    let mut file = File::open(path).map_err(failed)?;
    let size = file.metadata().map_err(failed)?.len();
    let mut tail = Vec::new();
    file.seek(io::SeekFrom::Start(size.saturating_sub(line.len() as u64)))
        .map_err(failed)?;
    file.read_to_end(&mut tail).map_err(failed)?;
    if tail == line {
        return Ok(entries.last().cloned());
    }
    Ok(parsed.read(path)?.last().cloned())
}

/// This process has just added `line` to `file`, which had the stamp `before`. The caller holds the exclusive stream
/// lock since before it took that stamp.
pub(crate) fn appended(path: &Path, file: &File, before: Option<Stamp>, line: &[u8]) {
    let slot = slot(path);
    let mut parsed = slot.lock().unwrap_or_else(PoisonError::into_inner);
    let Some((known, compared)) = parsed.known.take() else {
        return;
    };
    let (Some(after), Ok(added)) = (stamp(file), parse_entry_lines(line)) else {
        return;
    };
    if before != Some(known) || after.size != known.size + line.len() as u64 {
        return;
    }
    // A caller still holds the entries from before. The next read takes the line from the file: that costs less than a
    // copy of the whole history here, under the exclusive lock.
    let Some(entries) = Arc::get_mut(&mut parsed.entries) else {
        return;
    };
    entries.extend(added);
    parsed.bytes.extend_from_slice(line);
    parsed.known = Some((after, compared));
}

/// The same entries with their chain checked, and the MMR they commit to.
pub(crate) fn verified_entries(path: &Path) -> Result<(Arc<Entries>, MmrState), ForgeError> {
    let slot = slot(path);
    let mut parsed = slot.lock().unwrap_or_else(PoisonError::into_inner);
    let entries = parsed.read(path)?;
    let parsed = &mut *parsed;
    parsed.chain.extend(&parsed.entries)?;
    if entries.len() == parsed.entries.len() {
        return Ok((entries, parsed.chain.mmr.clone()));
    }
    let mut chain = parsed.chain.clone();
    chain.extend(&entries)?;
    Ok((entries, chain.mmr))
}

/// Whether `file` starts with `seen`, leaving it just after. The bytes pass through one small buffer, because a
/// buffer as large as the stream cost more to fill than the comparison itself.
fn continues(file: &mut File, seen: &[u8]) -> io::Result<bool> {
    let mut buffer = [0; 64 * 1024];
    let mut rest = seen;
    while !rest.is_empty() {
        let wanted = rest.len().min(buffer.len());
        let (now, later) = rest.split_at(match file.read(&mut buffer[..wanted]) {
            Ok(0) => return Ok(false),
            Ok(read) => read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        });
        if buffer[..now.len()] != *now {
            return Ok(false);
        }
        rest = later;
    }
    Ok(true)
}

impl Parsed {
    /// The entries as a plain read gives them: without a comparison while the system says the file is the same.
    fn current(&mut self, path: &Path) -> Result<Arc<Entries>, ForgeError> {
        if let Some((known, compared)) = self.known {
            let now = File::open(path).map_err(|e| ForgeError::io("read entries", e))?;
            if compared.elapsed() < COMPARED_FOR && stamp(&now) == Some(known) {
                return Ok(self.entries.clone());
            }
        }
        self.read(path)
    }

    fn read(&mut self, path: &Path) -> Result<Arc<Entries>, ForgeError> {
        let failed = |e| ForgeError::io("read entries", e);
        let mut file = File::open(path).map_err(failed)?;
        let compared = Instant::now();
        let before = stamp(&file);
        self.known = None;
        if !continues(&mut file, &self.bytes).map_err(failed)? {
            *self = Self::default();
            file.rewind().map_err(failed)?;
        }
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(failed)?;
        let whole = bytes
            .iter()
            .rposition(|byte| *byte == b'\n')
            .map_or(0, |at| at + 1);
        let added = parse_entry_lines(&bytes[..whole])?;
        let unfinished = parse_entry_lines(&bytes[whole..])?;
        if !added.is_empty() {
            // Copies the list only while another caller still holds the one from before.
            Arc::make_mut(&mut self.entries).extend(added);
        }
        self.bytes.extend_from_slice(&bytes[..whole]);
        if whole == bytes.len() && stamp(&file) == before {
            self.known = before.map(|stamp| (stamp, compared));
        }
        let mut entries = self.entries.clone();
        if !unfinished.is_empty() {
            Arc::make_mut(&mut entries).extend(unfinished);
        }
        Ok(entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::LedgerStream;
    use serde_json::json;
    use std::{fs, io::Write, path::PathBuf};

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

    /// Held by tests that need a stream to stay among the kept ones, and by the one that pushes them out.
    static KEPT: Mutex<()> = Mutex::new(());

    /// Files changed twice within one tick of the system clock can have the same change time.
    fn tick() {
        std::thread::sleep(Duration::from_millis(20));
    }

    #[test]
    fn a_key_finds_its_entries_after_appends_by_anyone_and_after_an_edit_in_place() {
        let root = tempfile::tempdir().unwrap();
        let (stream, path) = stream(root.path(), 3);
        let check = |entries: &Entries| {
            for entry in entries.iter() {
                let Some(key) = entry.idempotency_key.as_deref() else {
                    continue;
                };
                let searched: Vec<_> = entries
                    .iter()
                    .filter(|e| e.idempotency_key.as_deref() == Some(key))
                    .collect();
                assert_eq!(entries.with_key(key).collect::<Vec<_>>(), searched);
                assert_eq!(
                    entries.of_kind(&entry.record_kind, key),
                    searched
                        .iter()
                        .copied()
                        .find(|e| e.record_kind == entry.record_kind)
                );
            }
        };
        let commit = |kind: &str, key: &str| {
            stream
                .commit_typed_new(kind, key, vec![], &json!({"kind": kind}), vec![])
                .unwrap();
        };
        commit("first", "shared");
        check(&stream.read_entries().unwrap());
        commit("second", "shared");
        commit("second", "own");
        let entries = stream.read_entries().unwrap();
        check(&entries);
        assert_eq!(entries.with_key("shared").count(), 2);
        assert!(entries.of_kind("first", "own").is_none());
        assert!(entries.with_key("absent").next().is_none());

        let text = fs::read_to_string(&path).unwrap();
        tick();
        fs::write(&path, text.replace("\"shared\"", "\"edited\"")).unwrap();
        let entries = stream.read_entries().unwrap();
        assert_eq!(entries.with_key("shared").count(), 0);
        assert_eq!(entries.with_key("edited").count(), 2);
    }

    #[test]
    fn plain_reads_compare_the_file_again_after_a_while_and_checked_reads_always() {
        let _kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
        let root = tempfile::tempdir().unwrap();
        let (stream, path) = stream(root.path(), 2);
        let slot = slot(&path);
        let compared = || slot.lock().unwrap().known.map(|(_, at)| at);
        assert_eq!(numbers(&stream), [0, 1]);
        let first = compared();
        assert_eq!(first.is_some(), cfg!(unix));
        if !cfg!(unix) {
            return;
        }
        // A line of this process is known without reading the others again.
        stream
            .append("note", vec![], json!({ "n": 2 }), vec![])
            .unwrap();
        assert_eq!(numbers(&stream), [0, 1, 2]);
        assert_eq!(compared(), first);
        stream.verify().unwrap();
        assert!(compared() > first);
        let long_ago = Instant::now().checked_sub(COMPARED_FOR);
        if let (Some((_, at)), Some(long_ago)) = (&mut slot.lock().unwrap().known, long_ago) {
            *at = long_ago;
        }
        let second = compared();
        assert_eq!(numbers(&stream), [0, 1, 2]);
        assert!(compared() > second);
    }

    #[test]
    fn an_append_builds_on_the_last_line_in_the_file_and_not_on_the_one_it_knows() {
        let _kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
        let root = tempfile::tempdir().unwrap();
        let (stream, path) = stream(root.path(), 3);
        assert_eq!(numbers(&stream), [0, 1, 2]);
        let original = fs::read_to_string(&path).unwrap();
        fs::write(&path, original.replacen("{\"n\":2}", "{\"n\":9}", 1)).unwrap();
        // As if the system had not noticed the change, as with a write through a memory mapping.
        let now = stamp(&File::open(&path).unwrap()).map(|stamp| (stamp, Instant::now()));
        slot(&path).lock().unwrap().known = now;
        let last = last_entry(&path).unwrap().unwrap();
        assert_eq!(last.payload["n"], 9);
        assert_eq!(numbers(&stream), [0, 1, 9]);

        // Rows that a caller still holds stay as they were, and the next read has the new one.
        fs::write(&path, &original).unwrap();
        tick();
        let held = stream.read_entries().unwrap();
        stream
            .append("note", vec![], json!({ "n": 3 }), vec![])
            .unwrap();
        assert_eq!(held.len(), 3);
        assert_eq!(numbers(&stream), [0, 1, 2, 3]);
    }

    #[test]
    fn every_read_says_what_the_file_holds_now() {
        let root = tempfile::tempdir().unwrap();
        let (stream, path) = stream(root.path(), 3);
        assert_eq!(numbers(&stream), [0, 1, 2]);
        let original = fs::read_to_string(&path).unwrap();

        // Same length, same last line: only the bytes of an early row differ.
        tick();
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
    fn a_checked_stream_is_checked_again_where_it_changed() {
        let root = tempfile::tempdir().unwrap();
        let (stream, path) = stream(root.path(), 3);
        assert_eq!(stream.verified_snapshot_locked().unwrap().len(), 3);
        let original = fs::read_to_string(&path).unwrap();

        // An early row, long checked, is changed in place. Then it is put back, and a row is added.
        fs::write(&path, original.replacen("{\"n\":1}", "{\"n\":8}", 1)).unwrap();
        for _ in 0..2 {
            let error = stream.verified_snapshot_locked().unwrap_err().to_string();
            assert!(error.contains("payload hash mismatch"), "{error}");
        }
        fs::write(&path, &original).unwrap();
        let added = stream
            .append("note", vec![], json!({ "n": 3 }), vec![])
            .unwrap();
        assert_eq!(stream.verified_snapshot_locked().unwrap().len(), 4);

        // A bad row after checked ones: the rows before it stay good, and it is refused every time.
        let good = fs::read_to_string(&path).unwrap();
        let mut again = added.clone();
        again.append_ordinal = 4;
        again.previous_entry_hash = Some(added.entry_hash.clone());
        let row = serde_json::to_string(&again).unwrap();
        fs::write(&path, format!("{good}{row}\n")).unwrap();
        for _ in 0..2 {
            let error = stream.verify().unwrap_err().to_string();
            assert!(error.contains("duplicate entry_ulid"), "{error}");
        }
        fs::write(&path, &good).unwrap();
        assert!(stream.verify().is_ok());

        // The kept MMR is compared each time too.
        let mmr = root.path().join("ledgers/parsed/mmr.json");
        let kept = fs::read_to_string(&mmr).unwrap();
        fs::write(
            &mmr,
            kept.replacen("\"leaf_count\":4", "\"leaf_count\":5", 1),
        )
        .unwrap();
        assert!(stream.verify().is_err());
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
    fn a_grown_list_shares_the_rows_of_the_one_before() {
        let root = tempfile::tempdir().unwrap();
        let (stream, path) = stream(root.path(), 3);
        // Its own instance: another test may push this stream out of the shared ones.
        let mut parsed = Parsed::default();
        let before = parsed.read(&path).unwrap();
        stream
            .append("note", vec![], json!({ "n": 3 }), vec![])
            .unwrap();
        let after = parsed.read(&path).unwrap();
        assert_eq!((before.len(), after.len()), (3, 4));
        for (old, new) in before.iter().zip(after.iter()) {
            assert!(std::ptr::eq(&**old, &**new));
        }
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
        let _kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
        let root = tempfile::tempdir().unwrap();
        let (stream, _) = stream(root.path(), 1);
        for n in 0..KEPT_STREAMS * 2 {
            slot(&root.path().join(n.to_string()));
        }
        assert!(STREAMS.lock().unwrap().len() <= KEPT_STREAMS);
        assert_eq!(numbers(&stream), [0]);
    }

    #[test]
    fn a_subject_finds_its_entries_after_appends_and_edits() {
        let root = tempfile::tempdir().unwrap();
        let (stream, path) = stream(root.path(), 1);
        let check = |entries: &Entries| {
            for subject in ["cognate", "op-1", "op-2", "absent"] {
                let searched: Vec<_> = entries
                    .iter()
                    .filter(|e| e.subject_refs.iter().any(|s| s == subject))
                    .collect();
                assert_eq!(entries.with_subject(subject).collect::<Vec<_>>(), searched);
            }
        };
        stream
            .append(
                "decision",
                vec!["cognate".into(), "op-1".into(), "op-1".into()],
                json!({ "n": 1 }),
                vec![],
            )
            .unwrap();
        check(&stream.read_entries().unwrap());
        stream
            .append(
                "evidence",
                vec!["cognate".into(), "op-1".into()],
                json!({ "n": 2 }),
                vec![],
            )
            .unwrap();
        stream
            .append(
                "decision",
                vec!["cognate".into(), "op-2".into()],
                json!({ "n": 3 }),
                vec![],
            )
            .unwrap();
        let entries = stream.read_entries().unwrap();
        check(&entries);
        assert_eq!(entries.with_subject("op-1").count(), 2);
        assert_eq!(entries.with_subject("op-2").count(), 1);
        assert_eq!(entries.with_subject("absent").count(), 0);

        let text = fs::read_to_string(&path).unwrap();
        tick();
        fs::write(&path, text.replace("\"op-1\"", "\"op-9\"")).unwrap();
        let entries = stream.read_entries().unwrap();
        assert_eq!(entries.with_subject("op-1").count(), 0);
        assert_eq!(entries.with_subject("op-9").count(), 2);
    }

    #[test]
    fn small_streams_do_not_evict_large_hot_stream() {
        let _kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
        let root = tempfile::tempdir().unwrap();
        let hot = LedgerStream::open(root.path(), "hot-large", "test").unwrap();
        let payload = "x".repeat(20 * 1024);
        hot.append(
            "note",
            vec!["hot".into()],
            json!({ "pad": payload }),
            vec![],
        )
        .unwrap();
        let hot_path = hot.entries_path();
        assert_eq!(hot.read_entries().unwrap().len(), 1);
        let before = slot(&hot_path).lock().unwrap().known.map(|(_, at)| at);
        let before_bytes = slot(&hot_path).lock().unwrap().bytes.len();
        assert_eq!(before.is_some(), cfg!(unix));
        assert!(before_bytes > SMALL_STREAM_BYTES);

        for n in 0..KEPT_STREAMS * 2 {
            let small = LedgerStream::open(root.path(), format!("small-{n}"), "test").unwrap();
            small
                .append("note", vec![], json!({ "n": n }), vec![])
                .unwrap();
            assert_eq!(small.read_entries().unwrap().len(), 1);
        }

        let streams = STREAMS.lock().unwrap();
        assert!(streams.len() <= KEPT_STREAMS);
        assert!(streams.iter().any(|(p, _)| p == &hot_path));
        drop(streams);
        let hot_slot = slot(&hot_path);
        let hot_guard = hot_slot.lock().unwrap();
        assert_eq!(hot_guard.bytes.len(), before_bytes);
        if cfg!(unix) {
            assert_eq!(hot_guard.known.map(|(_, at)| at), before);
        }
    }
}

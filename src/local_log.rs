//! Off-thread event reader. Never hold the display lock over filesystem I/O.
use crate::journal::{Entry, Journal};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::time::SystemTime;

// Rotation normally happens at 512 KiB. Bound reads even after failed rotation.
const MAX_ROWS: usize = 32768;
const MAX_BYTES: u64 = 1024 * 1024;
type Stamp = Option<(SystemTime, u64)>;

pub(super) struct History {
    requested: AtomicBool,
    current: Mutex<Arc<Journal>>,
}

impl Default for History {
    fn default() -> Self {
        Self {
            requested: AtomicBool::new(true),
            current: Mutex::new(Arc::new(Journal::prepare(vec![], 0))),
        }
    }
}
impl History {
    pub fn snapshot(&self) -> Arc<Journal> {
        self.requested.store(true, Ordering::Relaxed);
        self.current.lock().unwrap().clone()
    }

    pub fn refresh(&self, path: &Path, previous: &mut Stamp) -> io::Result<bool> {
        if !self.requested.swap(false, Ordering::Relaxed) {
            return Ok(false);
        }
        let outcome = self.refresh_requested(path, previous);
        if outcome.is_err() {
            self.requested.store(true, Ordering::Relaxed);
        }
        outcome
    }
    fn refresh_requested(&self, path: &Path, previous: &mut Stamp) -> io::Result<bool> {
        let stamp = match path.metadata() {
            Ok(meta) => Some((meta.modified()?, meta.len())),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(e),
        };
        if *previous == stamp {
            return Ok(false);
        }
        let rows = if stamp.is_some() {
            read_tail(std::fs::File::open(path)?, MAX_BYTES)?
        } else {
            vec![]
        };
        let next = Arc::new(Journal::prepare(rows, 0));
        *self.current.lock().unwrap() = next;
        *previous = stamp;
        Ok(true)
    }
}

fn read_tail(mut input: impl Read + Seek, limit: u64) -> io::Result<Vec<Entry>> {
    let len = input.seek(SeekFrom::End(0))?;
    let start = len.saturating_sub(limit + 1);
    input.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::new();
    input.take(limit + 1).read_to_end(&mut bytes)?;
    let cut = if len > limit {
        bytes
            .iter()
            .position(|&b| b == b'\n')
            .map_or(bytes.len(), |i| i + 1)
    } else {
        0
    };
    Ok(String::from_utf8_lossy(&bytes[cut..])
        .lines()
        .rev()
        .filter(|s| !s.is_empty())
        .take(MAX_ROWS)
        .map(Entry::local)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tiny_rows_are_bounded_before_parsing() {
        let data = "x\n".repeat(MAX_ROWS + 5);
        assert_eq!(
            read_tail(io::Cursor::new(data), MAX_BYTES).unwrap().len(),
            MAX_ROWS
        );
    }
    #[test]
    fn bounded_tail_skips_partial_lines() {
        let data = "21  Старый\n22  Второй\n23  Новый\n";
        let rows = read_tail(
            io::Cursor::new(data),
            "22  Второй\n23  Новый\n".len() as u64,
        )
        .unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].msg, "Новый");
        assert!(read_tail(io::Cursor::new("неполная строка"), 4)
            .unwrap()
            .is_empty());
    }
    #[test]
    fn missing_path_clears_previous_log_once() {
        let events = History::default();
        let mut stamp = Some((SystemTime::UNIX_EPOCH, 20));
        let path = Path::new("target").join(format!("missing-log-{}", std::process::id()));
        assert!(events.refresh(&path, &mut stamp).unwrap());
        assert!(events.snapshot().rows.is_empty());
        assert!(!events.refresh(&path, &mut stamp).unwrap());
    }
}

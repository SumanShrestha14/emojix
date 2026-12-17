use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_RECENT: usize = 48;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    pub emoji: String,
    pub count: u32,
    pub last_used: u64,
}

pub fn default_history_path() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_STATE_HOME") {
        if !xdg.is_empty() {
            return Some(PathBuf::from(xdg).join("emojix").join("recent.tsv"));
        }
    }
    std::env::var("HOME")
        .ok()
        .filter(|h| !h.is_empty())
        .map(|h| PathBuf::from(h).join(".local/state/emojix/recent.tsv"))
}

pub fn load_history(path: &Path) -> Vec<HistoryEntry> {
    let Ok(content) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut entries = Vec::new();
    for line in content.lines() {
        let mut parts = line.split('\t');
        let Some(emoji) = parts.next().filter(|s| !s.is_empty()) else {
            continue;
        };
        let count = parts
            .next()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(1);
        let last_used = parts
            .next()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);
        entries.push(HistoryEntry {
            emoji: emoji.to_string(),
            count,
            last_used,
        });
    }
    entries.sort_by(|a, b| b.last_used.cmp(&a.last_used));
    entries.truncate(MAX_RECENT);
    entries
}

pub fn record_usage(path: &Path, entries: &mut Vec<HistoryEntry>, emoji: &str) {
    if emoji.is_empty() || emoji.contains('\t') || emoji.contains('\n') {
        return;
    }

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    if let Some(pos) = entries.iter().position(|e| e.emoji == emoji) {
        let mut existing = entries.remove(pos);
        existing.count = existing.count.saturating_add(1);
        existing.last_used = now;
        entries.insert(0, existing);
    } else {
        entries.insert(
            0,
            HistoryEntry {
                emoji: emoji.to_string(),
                count: 1,
                last_used: now,
            },
        );
    }
    entries.truncate(MAX_RECENT);

    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    let mut out = String::new();
    for e in entries.iter() {
        out.push_str(&format!("{}\t{}\t{}\n", e.emoji, e.count, e.last_used));
    }

    let tmp_path = path.with_extension("tsv.tmp");
    if fs::write(&tmp_path, out).is_ok() {
        let _ = fs::rename(&tmp_path, path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_and_reload_roundtrip() {
        let dir = std::env::temp_dir().join(format!("emojix-test-{}", std::process::id()));
        let path = dir.join("recent.tsv");
        let _ = fs::remove_dir_all(&dir);

        let mut entries = Vec::new();
        record_usage(&path, &mut entries, "🔥");
        record_usage(&path, &mut entries, "🚀");
        record_usage(&path, &mut entries, "🔥");

        let reloaded = load_history(&path);
        assert_eq!(reloaded.len(), 2);
        assert_eq!(reloaded[0].emoji, "🔥");
        assert_eq!(reloaded[0].count, 2);
        assert_eq!(reloaded[1].emoji, "🚀");

        let _ = fs::remove_dir_all(&dir);
    }
}

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_RECENT: usize = 12;

pub const DEFAULT_RECENT_EMOJIS: [&str; MAX_RECENT] = [
    "😀", "😂", "❤️", "🔥", "👍", "🎉", "🚀", "✨", "😍", "🙏", "💯", "😎",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    pub emoji: String,
    pub count: u32,
    pub last_used: u64,
}

pub fn default_history_path() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_STATE_HOME") {
        if !xdg.is_empty() {
            return Some(PathBuf::from(xdg).join("emojix").join("recent.json"));
        }
    }
    std::env::var("HOME")
        .ok()
        .filter(|h| !h.is_empty())
        .map(|h| PathBuf::from(h).join(".local/state/emojix/recent.json"))
}

pub fn curated_defaults() -> Vec<HistoryEntry> {
    DEFAULT_RECENT_EMOJIS
        .iter()
        .enumerate()
        .map(|(idx, &e)| HistoryEntry {
            emoji: e.to_string(),
            count: 1,
            last_used: (MAX_RECENT - idx) as u64,
        })
        .collect()
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn extract_json_str(obj: &str, key: &str) -> Option<String> {
    let pattern = format!("\"{}\"", key);
    let idx = obj.find(&pattern)?;
    let rest = &obj[idx + pattern.len()..];
    let colon = rest.find(':')?;
    let after_colon = rest[colon + 1..].trim_start();
    if !after_colon.starts_with('"') {
        return None;
    }
    let mut chars = after_colon[1..].chars();
    let mut out = String::new();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('/') => out.push('/'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some(other) => out.push(other),
                None => break,
            },
            other => out.push(other),
        }
    }
    None
}

fn extract_json_u64(obj: &str, key: &str) -> Option<u64> {
    let pattern = format!("\"{}\"", key);
    let idx = obj.find(&pattern)?;
    let rest = &obj[idx + pattern.len()..];
    let colon = rest.find(':')?;
    let after_colon = rest[colon + 1..].trim_start();
    let digits: String = after_colon.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse::<u64>().ok()
}

fn parse_history_json(raw: &str) -> Vec<HistoryEntry> {
    let mut entries = Vec::new();
    let mut in_str = false;
    let mut escaped = false;
    let mut obj_start: Option<usize> = None;

    for (idx, ch) in raw.char_indices() {
        if in_str {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '{' => obj_start = Some(idx),
            '}' => {
                if let Some(start) = obj_start.take() {
                    let obj = &raw[start..=idx];
                    if let Some(emoji) = extract_json_str(obj, "e").filter(|s| !s.is_empty()) {
                        // Deduplicate while preserving order
                        if !entries.iter().any(|e: &HistoryEntry| e.emoji == emoji) {
                            let count = extract_json_u64(obj, "count").unwrap_or(1) as u32;
                            let last_used = extract_json_u64(obj, "last_used").unwrap_or(0);
                            entries.push(HistoryEntry {
                                emoji,
                                count,
                                last_used,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }

    entries.truncate(MAX_RECENT);
    entries
}

fn save_history(path: &Path, entries: &[HistoryEntry]) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    let mut out = String::from("[\n");
    for (i, e) in entries.iter().take(MAX_RECENT).enumerate() {
        if i > 0 {
            out.push_str(",\n");
        }
        out.push_str(&format!(
            "  {{\"e\":\"{}\",\"count\":{},\"last_used\":{}}}",
            json_escape(&e.emoji),
            e.count,
            e.last_used
        ));
    }
    out.push_str("\n]\n");

    let tmp_path = path.with_extension("json.tmp");
    if fs::write(&tmp_path, out).is_ok() {
        let _ = fs::rename(&tmp_path, path);
    }
}

pub fn load_history(path: &Path) -> Vec<HistoryEntry> {
    match fs::read_to_string(path) {
        Ok(content) => {
            let parsed = parse_history_json(&content);
            if parsed.is_empty() {
                curated_defaults()
            } else {
                parsed
            }
        }
        Err(_) => {
            let defaults = curated_defaults();
            save_history(path, &defaults);
            defaults
        }
    }
}

pub fn record_usage(path: &Path, entries: &mut Vec<HistoryEntry>, emoji: &str) {
    if emoji.is_empty() || emoji.contains('\n') || emoji.contains('\r') {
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

    save_history(path, entries);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_history_path(name: &str) -> PathBuf {
        std::env::temp_dir()
            .join(format!("emojix-hist-test-{}-{}", std::process::id(), name))
            .join("recent.json")
    }

    #[test]
    fn first_launch_returns_12_curated_defaults() {
        let path = temp_history_path("defaults");
        let _ = fs::remove_dir_all(path.parent().unwrap());

        let loaded = load_history(&path);
        assert_eq!(loaded.len(), MAX_RECENT);
        assert_eq!(loaded[0].emoji, DEFAULT_RECENT_EMOJIS[0]);

        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn selecting_existing_moves_to_front_without_duplicate() {
        let path = temp_history_path("dedup");
        let _ = fs::remove_dir_all(path.parent().unwrap());

        let mut entries = load_history(&path);
        let third = entries[2].emoji.clone();
        record_usage(&path, &mut entries, &third);

        assert_eq!(entries.len(), MAX_RECENT);
        assert_eq!(entries[0].emoji, third);
        assert_eq!(entries.iter().filter(|e| e.emoji == third).count(), 1);

        let reloaded = load_history(&path);
        assert_eq!(reloaded[0].emoji, third);
        assert_eq!(reloaded.len(), MAX_RECENT);

        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn exceeding_12_evicts_oldest_and_preserves_zwj_sequences() {
        let path = temp_history_path("evict");
        let _ = fs::remove_dir_all(path.parent().unwrap());

        let mut entries = load_history(&path);
        let oldest = entries.last().unwrap().emoji.clone();
        let zwj_emoji = "👨🏽‍💻";
        record_usage(&path, &mut entries, zwj_emoji);

        assert_eq!(entries.len(), MAX_RECENT);
        assert_eq!(entries[0].emoji, zwj_emoji);
        assert!(!entries.iter().any(|e| e.emoji == oldest));

        let reloaded = load_history(&path);
        assert_eq!(reloaded[0].emoji, zwj_emoji);

        let _ = fs::remove_dir_all(path.parent().unwrap());
    }
}

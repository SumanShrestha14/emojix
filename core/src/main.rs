mod data;
mod history;
mod search;

use std::io::{self, BufRead, Write};
use std::path::PathBuf;

use history::{default_history_path, load_history, record_usage, HistoryEntry};

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 4);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

/// Minimal, allocation-light JSON string field extractor for flat request objects.
fn extract_json_str(line: &str, key: &str) -> Option<String> {
    let pattern = format!("\"{}\"", key);
    let idx = line.find(&pattern)?;
    let rest = &line[idx + pattern.len()..];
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

fn extract_json_usize(line: &str, key: &str) -> Option<usize> {
    let pattern = format!("\"{}\"", key);
    let idx = line.find(&pattern)?;
    let rest = &line[idx + pattern.len()..];
    let colon = rest.find(':')?;
    let after_colon = rest[colon + 1..].trim_start();
    let digits: String = after_colon.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse::<usize>().ok()
}

fn format_query_response(results: &[search::SearchResult]) -> String {
    let mut out = String::with_capacity(results.len() * 48 + 32);
    out.push_str("{\"ok\":true,\"items\":[");
    for (i, item) in results.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str("{\"e\":\"");
        out.push_str(&json_escape(&item.emoji));
        out.push_str("\",\"k\":\"");
        out.push_str(&json_escape(item.keywords));
        out.push_str("\",\"c\":\"");
        out.push_str(item.category);
        out.push_str("\"}");
    }
    out.push_str("]}");
    out
}

fn run_serve(hist_path: Option<PathBuf>, mut hist: Vec<HistoryEntry>) {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());

    for line_res in stdin.lock().lines() {
        let Ok(line) = line_res else { break };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let op = extract_json_str(trimmed, "op").unwrap_or_default();
        match op.as_str() {
            "query" => {
                let q = extract_json_str(trimmed, "q").unwrap_or_default();
                let cat = extract_json_str(trimmed, "cat").unwrap_or_else(|| "all".to_string());
                let limit = extract_json_usize(trimmed, "limit").unwrap_or(400);
                let results = search::search(&q, &cat, limit, &hist);
                let resp = format_query_response(&results);
                let _ = writeln!(out, "{}", resp);
                let _ = out.flush();
            }
            "record" => {
                if let Some(emoji) = extract_json_str(trimmed, "e") {
                    if let Some(ref path) = hist_path {
                        record_usage(path, &mut hist, &emoji);
                    }
                }
                let _ = writeln!(out, "{{\"ok\":true}}");
                let _ = out.flush();
            }
            "ping" => {
                let _ = writeln!(out, "{{\"ok\":true,\"pong\":true}}");
                let _ = out.flush();
            }
            _ => {
                let _ = writeln!(out, "{{\"ok\":false,\"error\":\"unknown_op\"}}");
                let _ = out.flush();
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let hist_path = default_history_path();
    let mut hist = hist_path
        .as_deref()
        .map(load_history)
        .unwrap_or_default();

    match args.get(1).map(|s| s.as_str()) {
        Some("--serve") | Some("serve") => {
            run_serve(hist_path, hist);
        }
        Some("record") => {
            if let Some(emoji) = args.get(2) {
                if let Some(ref path) = hist_path {
                    record_usage(path, &mut hist, emoji);
                }
            }
        }
        Some("query") => {
            let mut cat = "all".to_string();
            let mut limit = 100_usize;
            let mut query_parts = Vec::new();
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--cat" if i + 1 < args.len() => {
                        cat = args[i + 1].clone();
                        i += 2;
                    }
                    "--limit" if i + 1 < args.len() => {
                        limit = args[i + 1].parse().unwrap_or(100);
                        i += 2;
                    }
                    other => {
                        query_parts.push(other);
                        i += 1;
                    }
                }
            }
            let q = query_parts.join(" ");
            let results = search::search(&q, &cat, limit, &hist);
            println!("{}", format_query_response(&results));
        }
        _ => {
            eprintln!("Usage: emojix-core [--serve | query [--cat CAT] [--limit N] <QUERY> | record <EMOJI>]");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_extract_handles_escaped_quotes() {
        let line = r#"{"op":"query","q":"\"hello\"","cat":"smileys","limit":50}"#;
        assert_eq!(extract_json_str(line, "op").as_deref(), Some("query"));
        assert_eq!(extract_json_str(line, "q").as_deref(), Some("\"hello\""));
        assert_eq!(extract_json_str(line, "cat").as_deref(), Some("smileys"));
        assert_eq!(extract_json_usize(line, "limit"), Some(50));
    }
}

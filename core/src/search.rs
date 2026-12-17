use std::borrow::Cow;
use std::collections::HashMap;

use crate::data::{Category, EmojiEntry, EMOJIS};
use crate::history::HistoryEntry;

pub struct SearchResult {
    pub emoji: Cow<'static, str>,
    pub keywords: &'static str,
    pub category: &'static str,
}

/// Fuzzy subsequence match: returns true if all chars of `needle` appear in `haystack` in order.
fn is_subsequence(needle: &str, haystack: &str) -> bool {
    let mut h_chars = haystack.chars();
    for nc in needle.chars() {
        if !h_chars.any(|hc| hc == nc) {
            return false;
        }
    }
    true
}

/// Score a single token against an emoji's space-delimited keywords.
/// Higher is better; `None` means no match.
fn score_token(token: &str, keywords: &str) -> Option<i32> {
    let mut best: Option<i32> = None;

    for (word_idx, word) in keywords.split_whitespace().enumerate() {
        let word_score = if word == token {
            1000
        } else if word.starts_with(token) {
            700
        } else if word.contains(token) {
            400
        } else {
            continue;
        };

        // Slight preference for earlier keywords in the entry
        let pos_bonus = 20_i32.saturating_sub(word_idx as i32);
        let candidate = word_score + pos_bonus;
        best = Some(best.map_or(candidate, |b| b.max(candidate)));
    }

    if best.is_some() {
        return best;
    }

    // Fallback: fuzzy subsequence against the full keyword string for queries >= 2 chars
    if token.chars().count() >= 2 && is_subsequence(token, keywords) {
        return Some(100);
    }

    None
}

fn score_entry(tokens: &[&str], entry: &EmojiEntry, usage_bonus: i32) -> Option<i32> {
    if tokens.is_empty() {
        return Some(usage_bonus);
    }

    let mut total = 0_i32;
    for token in tokens {
        total += score_token(token, entry.keywords)?;
    }

    Some(total + usage_bonus)
}

pub fn search(
    query: &str,
    category: &str,
    limit: usize,
    history: &[HistoryEntry],
) -> Vec<SearchResult> {
    let max = limit.min(EMOJIS.len());
    if max == 0 {
        return Vec::new();
    }

    let norm_query = query.trim().to_lowercase();
    let tokens: Vec<&str> = norm_query.split_whitespace().collect();

    let usage_map: HashMap<&str, i32> = history
        .iter()
        .enumerate()
        .map(|(idx, h)| {
            let recency_bonus = (history.len().saturating_sub(idx)) as i32 * 4;
            let count_bonus = (h.count.min(25) as i32) * 3;
            (h.emoji.as_str(), recency_bonus + count_bonus)
        })
        .collect();

    // Special handling for "recent" category when query is empty:
    // return up to 12 most recent distinct emojis in exact MRU order.
    if category == "recent" && tokens.is_empty() {
        let mut out = Vec::with_capacity(history.len().min(max));
        for h in history {
            if let Some(entry) = EMOJIS.iter().find(|e| e.emoji == h.emoji) {
                out.push(SearchResult {
                    emoji: Cow::Borrowed(entry.emoji),
                    keywords: entry.keywords,
                    category: entry.category.as_str(),
                });
            } else {
                out.push(SearchResult {
                    emoji: Cow::Owned(h.emoji.clone()),
                    keywords: "",
                    category: "recent",
                });
            }
            if out.len() >= max {
                break;
            }
        }
        return out;
    }

    // When searching from "recent" or "all", search across the full emoji library.
    let target_cat = if category == "all" || category == "recent" || category.is_empty() {
        None
    } else {
        Category::from_str(category)
    };

    let mut scored: Vec<(i32, usize, &'static EmojiEntry)> = Vec::new();

    for (idx, entry) in EMOJIS.iter().enumerate() {
        if let Some(cat) = target_cat {
            if entry.category != cat {
                continue;
            }
        }

        let bonus = usage_map.get(entry.emoji).copied().unwrap_or(0);
        if let Some(score) = score_entry(&tokens, entry, bonus) {
            scored.push((score, idx, entry));
        }
    }

    if !tokens.is_empty() {
        // Sort by descending score, then preserve canonical dataset order
        scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    }

    scored
        .into_iter()
        .take(max)
        .map(|(_, _, entry)| SearchResult {
            emoji: Cow::Borrowed(entry.emoji),
            keywords: entry.keywords,
            category: entry.category.as_str(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_match_ranks_above_substring() {
        let results = search("fire", "all", 20, &[]);
        assert!(!results.is_empty());
        assert_eq!(results[0].emoji, "🔥");
    }

    #[test]
    fn category_filter_scopes_results() {
        let results = search("", "flags", 500, &[]);
        assert!(!results.is_empty());
        assert!(results.iter().all(|r| r.category == "flags"));
    }

    #[test]
    fn recent_category_returns_history_order() {
        let hist = vec![
            HistoryEntry {
                emoji: "🚀".to_string(),
                count: 2,
                last_used: 200,
            },
            HistoryEntry {
                emoji: "🔥".to_string(),
                count: 5,
                last_used: 100,
            },
        ];
        let results = search("", "recent", 10, &hist);
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].emoji, "🚀");
        assert_eq!(results[1].emoji, "🔥");
    }

    #[test]
    fn multi_token_search_narrows_results() {
        let results = search("smiling heart", "all", 20, &[]);
        assert!(!results.is_empty());
        assert!(results.iter().any(|r| r.emoji == "🥰"));
    }

    #[test]
    fn searching_from_recent_searches_full_library() {
        let hist = vec![HistoryEntry {
            emoji: "😀".to_string(),
            count: 1,
            last_used: 100,
        }];
        let results = search("rocket", "recent", 20, &hist);
        assert!(!results.is_empty());
        assert_eq!(results[0].emoji, "🚀");
    }
}

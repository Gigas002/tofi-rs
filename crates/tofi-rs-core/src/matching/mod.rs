//! Matching algorithms.
//!
//! # Algorithms
//!
//! | Variant | Behaviour |
//! |---|---|
//! | [`Normal`] | Case-insensitive substring; all words must appear |
//! | [`Prefix`] | Each word must be a prefix of the candidate |
//! | [`Fuzzy`]  | fts_fuzzy_match v0.2.0–style recursive scoring |
//!
//! All algorithms:
//! - Split the query on whitespace (NFC-normalised first).
//! - Return `i32::MIN` if any word fails to match.
//! - Return a larger score for a better match (suitable for descending sort).
//!
//! # Integration with `string_table`
//!
//! ```rust,ignore
//! use tofi_rs_core::matching::{MatchingAlgorithm, match_words};
//!
//! let results = candidates.filter(query, |s| {
//!     let score = match_words(MatchingAlgorithm::Fuzzy, query, s);
//!     if score == i32::MIN { None } else { Some(score) }
//! });
//! ```
//!
//! [`Normal`]: MatchingAlgorithm::Normal
//! [`Prefix`]: MatchingAlgorithm::Prefix
//! [`Fuzzy`]: MatchingAlgorithm::Fuzzy

use crate::unicode::{
    utf8_normalize, utf8_strcasestr, utf8_strlen, utf32_isalnum, utf32_islower, utf32_isupper,
};

/// The matching algorithm to use when filtering candidates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MatchingAlgorithm {
    /// Case-insensitive substring match; each query word must appear anywhere
    /// in the candidate. Score = negative sum of byte offsets from string start
    /// (earlier matches score higher).
    #[default]
    Normal,

    /// Each query word must appear as a **prefix** of the candidate.
    /// Score = negative sum of unmatched suffix lengths.
    Prefix,

    /// Fuzzy matching (fts_fuzzy_match v0.2.0, public domain).
    /// All query characters must appear in order; score rewards adjacency,
    /// separator and CamelCase transitions.
    Fuzzy,
}

/// Dispatch to the appropriate algorithm and return its score.
///
/// Returns `i32::MIN` if the candidate does not match.
/// Larger values are better.
pub fn match_words(algorithm: MatchingAlgorithm, patterns: &str, s: &str) -> i32 {
    match algorithm {
        MatchingAlgorithm::Normal => simple_match_words(patterns, s),
        MatchingAlgorithm::Prefix => prefix_match_words(patterns, s),
        MatchingAlgorithm::Fuzzy => fuzzy_match_words(patterns, s),
    }
}

// ── Normal (simple substring) ─────────────────────────────────────────────────

/// Returns the negative sum of byte offsets at which each query word appears
/// in `s` (all words must be found), or `i32::MIN` on any miss.
fn simple_match_words(patterns: &str, s: &str) -> i32 {
    let normalised = utf8_normalize(patterns);
    let mut score: i32 = 0;
    for word in normalised.split_ascii_whitespace() {
        match utf8_strcasestr(s, word) {
            Some(offset) => {
                score = score.saturating_sub(offset as i32);
            }
            None => return i32::MIN,
        }
    }
    score
}

// ── Prefix ────────────────────────────────────────────────────────────────────

/// Each query word must appear at position 0 of `s`; score = negative sum of
/// unmatched suffix codepoint counts, or `i32::MIN` on any miss.
fn prefix_match_words(patterns: &str, s: &str) -> i32 {
    let normalised = utf8_normalize(patterns);
    let mut score: i32 = 0;
    for word in normalised.split_ascii_whitespace() {
        match utf8_strcasestr(s, word) {
            Some(0) => {
                let penalty = (utf8_strlen(s) as i32) - (utf8_strlen(word) as i32);
                score = score.saturating_sub(penalty);
            }
            _ => return i32::MIN,
        }
    }
    score
}

// ── Fuzzy ─────────────────────────────────────────────────────────────────────

/// Sums `fuzzy_match` over each query word; returns `i32::MIN` if any fails.
fn fuzzy_match_words(patterns: &str, s: &str) -> i32 {
    let normalised = utf8_normalize(patterns);
    let mut total: i32 = 0;
    for word in normalised.split_ascii_whitespace() {
        let word_score = fuzzy_match(word, s);
        if word_score == i32::MIN {
            return i32::MIN;
        }
        total = total.saturating_add(word_score);
    }
    total
}

/// Fuzzy-match a single `pattern` word against `s` (fts_fuzzy_match v0.2.0, public domain).
fn fuzzy_match(pattern: &str, s: &str) -> i32 {
    const UNMATCHED_LETTER_PENALTY: i32 = -1;

    if pattern.is_empty() {
        return 0;
    }

    let slen = utf8_strlen(s);
    let plen = utf8_strlen(pattern);

    if slen < plen {
        return i32::MIN;
    }

    // Penalise all unmatched characters upfront.
    let base_score = UNMATCHED_LETTER_PENALTY * (slen - plen) as i32;

    // For long strings, only find the first match (not the best), as
    // upstream does.
    if slen > 100 {
        return fuzzy_match_recurse(pattern, s, None, base_score, true, true);
    }

    match best_fuzzy_score(pattern, s) {
        Some(best) => base_score.saturating_add(best),
        None => i32::MIN,
    }
}

/// The best total of [`compute_score`] over every way to match `pattern`'s
/// characters, in order, against `haystack`'s; `None` when there is none.
///
/// Gives the same result as [`fuzzy_match_recurse`] without `first_match_only`,
/// which tries every combination and so takes exponential time (seconds for
/// a few repeated letters against one line). A match's score depends only on
/// where it lands, the character before that, and whether it directly follows
/// the previous match, so the best score with pattern character `i` at
/// haystack position `k` follows from the best scores for `i - 1`: the one
/// at `k - 1` (plus the adjacency bonus) or the best before that.
fn best_fuzzy_score(pattern: &str, haystack: &str) -> Option<i32> {
    let hay: Vec<char> = haystack.chars().collect();
    let lower = |c: char| c.to_lowercase().next().unwrap_or(c);
    let hay_lower: Vec<char> = hay.iter().copied().map(lower).collect();
    // The score of a match at `k`, `jump` characters after the previous
    // match (only 0 or not matters after the first pattern character).
    let score_at = |k: usize, jump: i32, first: bool| {
        compute_score(jump, first, hay[k], k.checked_sub(1).map(|j| hay[j]))
    };

    let mut prev_row: Vec<Option<i32>> = Vec::new();
    for (i, pc) in pattern.chars().map(lower).enumerate() {
        let row: Vec<Option<i32>> = if i == 0 {
            (0..hay.len())
                .map(|k| (hay_lower[k] == pc).then(|| score_at(k, k as i32, true)))
                .collect()
        } else {
            let mut row = vec![None; hay.len()];
            // Best of prev_row[..k - 1]: an earlier match with a gap after it.
            let mut best_before: Option<i32> = None;
            for k in 1..hay.len() {
                if k >= 2 {
                    best_before = best_before.max(prev_row[k - 2]);
                }
                if hay_lower[k] != pc {
                    continue;
                }
                let adjacent = prev_row[k - 1].map(|s| s + score_at(k, 0, false));
                let after_gap = best_before.map(|s| s + score_at(k, 1, false));
                row[k] = adjacent.max(after_gap);
            }
            row
        };
        prev_row = row;
    }
    prev_row.into_iter().flatten().max()
}

/// Recursively match `pattern` against `haystack`, accumulating scores.
///
/// - `prev_char`: the character immediately before the start of `haystack`
///   in the original string (needed for separator/CamelCase scoring).
/// - `score`: the score earned by the character match that led here.
/// - `first_char`: true for the first character of the pattern.
fn fuzzy_match_recurse(
    pattern: &str,
    haystack: &str,
    prev_char: Option<char>,
    score: i32,
    first_match_only: bool,
    first_char: bool,
) -> i32 {
    // Base case: entire pattern consumed — this branch matched.
    let Some(pattern_first) = pattern.chars().next() else {
        return score;
    };
    let pattern_rest = &pattern[pattern_first.len_utf8()..];

    let mut best_score = i32::MIN;
    let mut prev = prev_char;

    for (jump, (byte_idx, ch)) in (0_i32..).zip(haystack.char_indices()) {
        // Case-insensitive codepoint comparison.
        let ch_lower = ch.to_lowercase().next().unwrap_or(ch);
        let pf_lower = pattern_first.to_lowercase().next().unwrap_or(pattern_first);

        if ch_lower == pf_lower {
            let char_score = compute_score(jump, first_char, ch, prev);
            let haystack_after = &haystack[byte_idx + ch.len_utf8()..];
            let subscore = fuzzy_match_recurse(
                pattern_rest,
                haystack_after,
                Some(ch),
                char_score,
                first_match_only,
                false,
            );
            if subscore != i32::MIN {
                best_score = best_score.max(subscore);
            }
            if first_match_only {
                break;
            }
        }

        prev = Some(ch);
    }

    if best_score == i32::MIN {
        i32::MIN
    } else {
        score.saturating_add(best_score)
    }
}

/// Score a single character match within a fuzzy match pass.
///
/// Scoring system from fts_fuzzy_match v0.2.0 (public domain, Forrest Smith).
fn compute_score(jump: i32, first_char: bool, cur: char, prev: Option<char>) -> i32 {
    const ADJACENCY_BONUS: i32 = 15;
    const SEPARATOR_BONUS: i32 = 30;
    const CAMEL_BONUS: i32 = 30;
    const FIRST_LETTER_BONUS: i32 = 15;
    const LEADING_LETTER_PENALTY: i32 = -5;
    const MAX_LEADING_LETTER_PENALTY: i32 = -15;

    let mut score: i32 = 0;

    // Consecutive match bonus.
    if !first_char && jump == 0 {
        score += ADJACENCY_BONUS;
    }

    // CamelCase / separator bonuses (requires knowing the previous char).
    if let Some(p) = prev.filter(|_| !first_char || jump > 0) {
        if utf32_isupper(cur) && utf32_islower(p) {
            score += CAMEL_BONUS;
        }
        if utf32_isalnum(cur) && !utf32_isalnum(p) {
            score += SEPARATOR_BONUS;
        }
    }

    // Match at the very start of the string.
    if first_char && jump == 0 {
        score += FIRST_LETTER_BONUS;
    }

    // Penalty for skipped leading characters.
    if first_char {
        score += (LEADING_LETTER_PENALTY * jump).max(MAX_LEADING_LETTER_PENALTY);
    }

    score
}

// ── Filtering a list ─────────────────────────────────────────────────────────

/// How much worse a keyword match ranks than the same name match (upstream's
/// value).
const KEYWORD_PENALTY: i32 = 20;

/// The entries of `all` that match `query`, best match first.
///
/// An entry that doesn't match by name may match by its `keywords` (same
/// index; drun entries' `Keywords`, or empty), ranked lower than a name match.
/// `all` is in history order, and the sort is stable, so equally good matches
/// keep it. An empty query keeps every entry.
pub fn filter(
    all: &[String],
    keywords: &[String],
    query: &str,
    algorithm: MatchingAlgorithm,
) -> Vec<String> {
    if query.is_empty() {
        return all.to_vec();
    }
    let mut scored: Vec<(i32, &String)> = all
        .iter()
        .enumerate()
        .filter_map(|(i, s)| {
            let mut score = match_words(algorithm, query, s);
            if score == i32::MIN
                && let Some(kw) = keywords.get(i).filter(|kw| !kw.is_empty())
            {
                score = match_words(algorithm, query, kw);
                if score != i32::MIN {
                    score = score.saturating_sub(KEYWORD_PENALTY);
                }
            }
            (score != i32::MIN).then_some((score, s))
        })
        .collect();
    scored.sort_by_key(|&(score, _)| std::cmp::Reverse(score));
    scored.into_iter().map(|(_, s)| s.clone()).collect()
}

#[cfg(test)]
mod tests;

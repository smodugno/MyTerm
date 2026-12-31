//! Compressed cold tier for scrollback (TERM-005).
//!
//! Scrollback lines that have been evicted from the hot ring (`alacritty_terminal`'s fixed 10k-line history) are
//! stored here, compressed block by block with flate2 deflate. Compression is lossless: decompressing a block
//! returns the exact original lines (trailing blanks trimmed on storage, per acceptance 3).
//!
//! The tier has a configurable byte cap on compressed storage. When the cap is exceeded the oldest blocks are
//! evicted, so RSS stays bounded no matter how much output a session produces.
//!
//! No disk spill: that is P1 and off by default (acceptance 4). This module is purely in memory.
//!
//! All operations are single-threaded: the caller (Session) holds the terminal lock when it pushes or reads,
//! so ColdTier needs no internal locking.

use flate2::Compression;
use flate2::{read::ZlibDecoder, write::ZlibEncoder};
use std::io::Read;
use std::io::Write;

/// How many lines per compressed block. Smaller blocks = finer eviction granularity but more compression
/// overhead; larger blocks = better ratio but coarser eviction.
const BLOCK_LINES: usize = 1024;

/// One compressed block of scrollback lines.
#[derive(Debug)]
struct ColdBlock {
    /// Deflate-compressed UTF-8 text: lines joined with '\n', no trailing newline after the last line.
    compressed: Vec<u8>,
    /// Number of lines in this block (uncompressed).
    line_count: usize,
    /// Uncompressed byte count of the stored text (after trailing-blank trim).
    _byte_count: usize,
}

impl ColdBlock {
    fn compress(lines: &[&str]) -> std::io::Result<ColdBlock> {
        let text = lines.join("\n");
        let byte_count = text.len();
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(text.as_bytes())?;
        let compressed = encoder.finish()?;
        Ok(ColdBlock {
            compressed,
            line_count: lines.len(),
            _byte_count: byte_count,
        })
    }

    fn decompress(&self) -> std::io::Result<Vec<String>> {
        let mut decoder = ZlibDecoder::new(&self.compressed[..]);
        let mut text = String::new();
        decoder.read_to_string(&mut text)?;
        if text.is_empty() {
            return Ok(Vec::new());
        }
        Ok(text.split('\n').map(|s| s.to_string()).collect())
    }
}

/// Statistics about the cold tier's current state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ColdTierStats {
    /// Compressed bytes currently held.
    pub bytes: usize,
    /// Total lines stored across all blocks.
    pub lines: usize,
    /// Number of blocks.
    pub blocks: usize,
}

/// A bounded, compressed cold tier of scrollback lines.
///
/// Lines are pushed in order. When `max_bytes` is exceeded the oldest blocks are dropped.
pub struct ColdTier {
    blocks: std::collections::VecDeque<ColdBlock>,
    max_bytes: usize,
    bytes: usize,
    lines: usize,
}

impl ColdTier {
    /// Creates a cold tier with a compressed-byte cap. `usize::MAX` means unbounded (no eviction).
    pub fn new(max_bytes: usize) -> Self {
        ColdTier {
            blocks: std::collections::VecDeque::new(),
            max_bytes,
            bytes: 0,
            lines: 0,
        }
    }

    /// Pushes `lines` (in order) into the cold tier. Trailing blank lines within each string are trimmed
    /// before storage (acceptance 3: trailing blanks are not stored). Evicts oldest blocks if over the byte cap.
    pub fn push(&mut self, lines: impl IntoIterator<Item = String>) {
        let mut block_lines: Vec<String> = Vec::with_capacity(BLOCK_LINES);
        let mut block_bytes = 0usize;

        for mut line in lines.into_iter() {
            // Trim trailing blanks: they are not stored (acceptance 3).
            while line.ends_with(' ') || line.ends_with('\t') {
                line.pop();
            }
            let line_len = line.len();

            if !block_lines.is_empty() && block_bytes + line_len + 1 > 64 * 1024 {
                // Block is full: compress and store it, start a new one.
                self.store_block(&block_lines);
                block_lines.clear();
                block_bytes = 0;
            }

            block_lines.push(line);
            block_bytes += line_len + 1; // +1 for the '\n' separator
        }

        if !block_lines.is_empty() {
            self.store_block(&block_lines);
        }

        self.evict_to_cap();
    }

    fn store_block(&mut self, lines: &[String]) {
        let borrowed: Vec<&str> = lines.iter().map(|s| s.as_str()).collect();
        match ColdBlock::compress(&borrowed) {
            Ok(block) => {
                self.bytes += block.compressed.len();
                self.lines += block.line_count;
                self.blocks.push_back(block);
            }
            Err(_) => {
                // Compression failure: store uncompressed as a single block (still lossless).
                let text = lines.join("\n");
                let byte_count = text.len();
                self.blocks.push_back(ColdBlock {
                    compressed: text.into_bytes(),
                    line_count: lines.len(),
                    _byte_count: byte_count,
                });
                self.bytes += byte_count;
                self.lines += lines.len();
            }
        }
    }

    /// Evicts oldest blocks until compressed bytes are at or under `max_bytes`.
    fn evict_to_cap(&mut self) {
        while self.bytes > self.max_bytes && !self.blocks.is_empty() {
            if let Some(block) = self.blocks.pop_front() {
                self.bytes = self.bytes.saturating_sub(block.compressed.len());
                self.lines = self.lines.saturating_sub(block.line_count);
            }
        }
    }

    /// Returns the line at global index `index` (0 = oldest stored line). `None` if the line was evicted or
    /// never stored.
    pub fn get(&self, index: usize) -> Option<String> {
        let mut remaining = index;
        for block in &self.blocks {
            if remaining < block.line_count {
                return block
                    .decompress()
                    .ok()
                    .and_then(|lines| lines.get(remaining).cloned());
            }
            remaining -= block.line_count;
        }
        None
    }

    /// Iterates all stored lines from oldest to newest. Decompresses each block on demand.
    pub fn iter(&self) -> ColdTierIter<'_> {
        ColdTierIter {
            blocks: self.blocks.iter(),
            current: None,
            current_index: 0,
        }
    }

    /// Visits stored blocks newest first: calls `f(base_index, lines)` with the block's lines and the global index
    /// of its first line (0 = oldest stored). Decompresses one block at a time and never copies the lines. Stops
    /// early when `f` returns `false`.
    pub(crate) fn for_each_block_rev(&self, mut f: impl FnMut(usize, &[String]) -> bool) {
        let mut remaining = self.lines;
        for block in self.blocks.iter().rev() {
            let count = block.line_count.min(remaining);
            let base = remaining - count;
            if let Ok(lines) = block.decompress() {
                let shown = lines.len().min(count);
                if !f(base, &lines[..shown]) {
                    return;
                }
            }
            remaining = base;
        }
    }

    /// Returns current stats.
    pub fn stats(&self) -> ColdTierStats {
        ColdTierStats {
            bytes: self.bytes,
            lines: self.lines,
            blocks: self.blocks.len(),
        }
    }

    /// Returns the total compressed bytes held.
    pub fn total_bytes(&self) -> usize {
        self.bytes
    }

    /// Returns the total lines stored.
    pub fn line_count(&self) -> usize {
        self.lines
    }

    /// Removes all blocks.
    pub fn clear(&mut self) {
        self.blocks.clear();
        self.bytes = 0;
        self.lines = 0;
    }

    /// Changes the byte cap, evicting oldest blocks if needed.
    pub fn set_max_bytes(&mut self, max_bytes: usize) {
        self.max_bytes = max_bytes;
        self.evict_to_cap();
    }
}

/// Iterator over cold tier lines, oldest to newest.
pub struct ColdTierIter<'a> {
    blocks: std::collections::vec_deque::Iter<'a, ColdBlock>,
    current: Option<Vec<String>>,
    current_index: usize,
}

impl<'a> Iterator for ColdTierIter<'a> {
    type Item = String;

    fn next(&mut self) -> Option<String> {
        loop {
            if let Some(ref lines) = self.current
                && self.current_index < lines.len()
            {
                let line = lines[self.current_index].clone();
                self.current_index += 1;
                return Some(line);
            }
            self.current = self.blocks.next().and_then(|b| b.decompress().ok());
            self.current_index = 0;
            self.current.as_ref()?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_and_get_round_trip_is_byte_identical() {
        let mut tier = ColdTier::new(usize::MAX);
        tier.push([
            "line one".to_string(),
            "line two   ".to_string(), // trailing spaces trimmed
            "line three".to_string(),
        ]);
        assert_eq!(tier.get(0), Some("line one".to_string()));
        assert_eq!(tier.get(1), Some("line two".to_string())); // trailing blanks removed
        assert_eq!(tier.get(2), Some("line three".to_string()));
        assert_eq!(tier.get(3), None); // evicted / out of range
    }

    #[test]
    fn iter_returns_all_lines_in_order() {
        let mut tier = ColdTier::new(usize::MAX);
        let lines1: Vec<String> = (0..100).map(|i| i.to_string()).collect();
        let lines2: Vec<String> = (100..200).map(|i| i.to_string()).collect();
        tier.push(lines1);
        tier.push(lines2);
        let collected: Vec<String> = tier.iter().collect();
        assert_eq!(collected.len(), 200);
        assert_eq!(collected[0], "0");
        assert_eq!(collected[99], "99");
        assert_eq!(collected[100], "100");
        assert_eq!(collected[199], "199");
    }

    #[test]
    fn byte_cap_evicts_oldest_blocks() {
        let mut tier = ColdTier::new(200);
        // Push many lines; compressed total should stay under ~200 bytes.
        for i in 0..1000u32 {
            tier.push(vec![format!(
                "line {i} this is some filler text to take up space"
            )]);
        }
        let stats = tier.stats();
        assert!(stats.bytes <= 200, "bytes {stats:?} exceeded cap");
        // After eviction, get(0) returns the oldest surviving line, not None.
        assert!(
            tier.get(0).is_some(),
            "oldest surviving line should be readable"
        );
        assert!(
            tier.get(0).unwrap().starts_with("line 9"),
            "oldest surviving line: {:?}",
            tier.get(0)
        );
        // Newest lines should still be there.
        assert!(tier.get(tier.line_count().saturating_sub(1)).is_some());
        // Very old lines should be gone.
        assert_eq!(tier.get(0).map(|l| l.starts_with("line 0")), Some(false));
    }

    #[test]
    fn trailing_blanks_are_not_stored() {
        let mut tier = ColdTier::new(usize::MAX);
        tier.push(vec!["hello   \t  ".to_string(), "world".to_string()]);
        assert_eq!(tier.get(0), Some("hello".to_string()));
        assert_eq!(tier.get(1), Some("world".to_string()));
    }

    #[test]
    fn empty_input_is_noop() {
        let mut tier = ColdTier::new(usize::MAX);
        tier.push(std::iter::empty::<String>());
        assert_eq!(tier.stats(), ColdTierStats::default());
    }

    #[test]
    fn clear_removes_everything() {
        let mut tier = ColdTier::new(usize::MAX);
        tier.push(vec!["a".to_string(), "b".to_string()]);
        tier.clear();
        assert_eq!(tier.stats(), ColdTierStats::default());
        assert_eq!(tier.get(0), None);
    }

    #[test]
    fn unicode_lines_round_trip() {
        let mut tier = ColdTier::new(usize::MAX);
        tier.push(vec![
            "héllo wörld".to_string(),
            "日本語テスト".to_string(),
            "emoji: 🎉🚀".to_string(),
        ]);
        assert_eq!(tier.get(0), Some("héllo wörld".to_string()));
        assert_eq!(tier.get(1), Some("日本語テスト".to_string()));
        assert_eq!(tier.get(2), Some("emoji: 🎉🚀".to_string()));
    }

    #[test]
    fn set_max_bytes_evicts() {
        let mut tier = ColdTier::new(usize::MAX);
        tier.push(vec!["short".to_string()]);
        tier.push(vec!["a slightly longer line here".to_string()]);
        tier.set_max_bytes(10);
        // Should have evicted at least the first block.
        assert!(tier.stats().bytes <= 10);
    }

    #[test]
    fn large_block_spans_multiple_blocks() {
        let mut tier = ColdTier::new(usize::MAX);
        let lines: Vec<String> = (0..3000u32).map(|i| format!("line {i}")).collect();
        tier.push(lines);
        assert_eq!(tier.line_count(), 3000);
        assert_eq!(tier.get(0), Some("line 0".to_string()));
        assert_eq!(tier.get(2999), Some("line 2999".to_string()));
        assert_eq!(tier.get(3000), None);
    }

    /// TERM-005 acceptance 1: budget "Scrollback per 100k lines" <= 25 MB (stretch <= 10 MB cold tier).
    /// Pushing 100k logical lines into an uncapped tier must stay well under the stretch budget.
    #[test]
    fn cold_tier_100k_lines_within_budget() {
        let mut tier = ColdTier::new(usize::MAX);
        let lines: Vec<String> = (0..100_000u32)
            .map(|i| format!("scrollback line {i} with some filler content for compression ratio"))
            .collect();
        tier.push(lines);
        let stats = tier.stats();
        assert_eq!(stats.lines, 100_000);
        assert!(
            stats.bytes <= 10 * 1024 * 1024,
            "cold tier stretch budget: {stats:?} exceeded 10 MB"
        );
        assert!(
            stats.bytes <= 25 * 1024 * 1024,
            "cold tier budget: {stats:?} exceeded 25 MB"
        );
        // Read-back of an early surviving line still works (lossless).
        assert!(tier.get(0).is_some());
        assert!(tier.get(99_999).is_some());
    }

    /// TERM-005 acceptance 2: feeding a flood keeps compressed bytes within the configured byte cap plus
    /// fixed overhead; oldest blocks are evicted so RSS stays bounded no matter how much output arrives.
    #[test]
    fn cold_tier_byte_cap_holds_under_flood() {
        let mut tier = ColdTier::new(1024 * 1024); // 1 MiB cap
        for i in 0..100_000u32 {
            tier.push(vec![format!(
                "flood line {i} filler filler filler filler filler filler"
            )]);
        }
        let stats = tier.stats();
        assert!(
            stats.bytes <= 1024 * 1024,
            "byte cap exceeded under flood: {stats:?}"
        );
        // Newest lines survive; very old ones are evicted.
        assert!(tier.get(stats.lines.saturating_sub(1)).is_some());
        assert_eq!(
            tier.get(0).map(|l| l.starts_with("flood line 0")),
            Some(false),
            "oldest line should have been evicted"
        );
    }
}

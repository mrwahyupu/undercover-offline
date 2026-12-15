//! Pasangan kata Civilian/Undercover.

use rand::seq::SliceRandom;
use rand::thread_rng;
use serde::{Deserialize, Serialize};

/// Katalog bawaan yang di-embed ke binary (tidak perlu akses file/jaringan).
pub const BUILTIN_WORDS_JSON: &str = include_str!("../../assets/words/id.json");

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordPair {
    /// `word_pair_id` di SQLite. Kosong berarti dihitung dari isi pasangan.
    #[serde(default)]
    pub id: String,
    pub civilian: String,
    pub undercover: String,
    pub category: String,
}

impl WordPair {
    pub fn new(category: &str, civilian: &str, undercover: &str) -> Self {
        let mut pair = Self {
            id: String::new(),
            civilian: civilian.trim().to_string(),
            undercover: undercover.trim().to_string(),
            category: category.trim().to_string(),
        };
        pair.id = pair.stable_id();
        pair
    }

    /// ID deterministik sehingga seed katalog idempoten.
    pub fn stable_id(&self) -> String {
        format!(
            "wp_{:016x}",
            fnv1a(&format!(
                "{}|{}|{}",
                normalize_word(&self.category),
                normalize_word(&self.civilian),
                normalize_word(&self.undercover)
            ))
        )
    }

    pub fn is_valid(&self) -> bool {
        !self.civilian.trim().is_empty()
            && !self.undercover.trim().is_empty()
            && !self.category.trim().is_empty()
            && normalize_word(&self.civilian) != normalize_word(&self.undercover)
    }
}

pub fn category_id(name: &str) -> String {
    format!("cat_{:016x}", fnv1a(&normalize_word(name)))
}

/// Normalisasi kata/nama: trim, huruf kecil, spasi ganda dirapatkan.
pub fn normalize_word(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Hash FNV-1a 64-bit (stabil lintas platform/versi Rust).
pub fn fnv1a(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WordSet {
    pub pairs: Vec<WordPair>,
}

impl WordSet {
    /// Membaca array JSON `[{civilian, undercover, category}]`.
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        let raw: Vec<WordPair> = serde_json::from_str(json)?;
        let pairs = raw
            .into_iter()
            .map(|p| WordPair::new(&p.category, &p.civilian, &p.undercover))
            .filter(WordPair::is_valid)
            .collect();
        Ok(Self { pairs })
    }

    pub fn random_pair(&self) -> Option<WordPair> {
        self.pairs.choose(&mut thread_rng()).cloned()
    }
}

impl Default for WordSet {
    fn default() -> Self {
        Self::from_json(BUILTIN_WORDS_JSON).expect("katalog kata bawaan harus valid")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_catalog_is_valid_and_unique() {
        let set = WordSet::default();
        assert!(set.pairs.len() >= 320);
        let mut per_category = std::collections::BTreeMap::new();
        for p in &set.pairs {
            *per_category.entry(p.category.as_str()).or_insert(0) += 1;
        }
        assert_eq!(per_category.len(), 8);
        for (cat, n) in &per_category {
            assert!(*n >= 40, "kategori {cat} hanya {n} pasangan");
        }
        let mut ids: Vec<_> = set.pairs.iter().map(|p| p.id.clone()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), set.pairs.len());
    }

    #[test]
    fn stable_id_ignores_case_and_spaces() {
        let a = WordPair::new("Hewan", "Kucing", "Anjing");
        let b = WordPair::new(" hewan ", "KUCING", "anjing  ");
        assert_eq!(a.id, b.id);
        assert!(!WordPair::new("X", "Sama", " sama ").is_valid());
    }
}

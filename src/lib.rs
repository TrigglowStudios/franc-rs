//! Detects the language of a text. A port of the JavaScript library [franc](https://github.com/wooorm/franc) by Titus
//! Wormer that gives the same answers, for programs that move from Node.js to Rust or share data with one.
//!
//! ```
//! let text = "Todos los seres humanos nacen libres e iguales en dignidad y derechos";
//! assert_eq!(franc::detect(text), Some("spa"));
//! assert_eq!(franc::detect("123"), None);
//! ```
//!
//! Languages are [ISO 639-3](https://iso639-3.sil.org/code_tables/639/data) codes. The longer the text, the better the
//! guess: a few words are easily taken for a related language. When you know which languages are possible, say so:
//!
//! ```
//! use franc::Detector;
//!
//! let detector = Detector::new().only(["spa", "eng", "por"]).min_length(3);
//! assert_eq!(detector.detect("o que você quer"), Some("por"));
//! ```
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod model;

use model::Model;
use std::collections::HashMap;

/// Only this much of a text is looked at, in UTF-16 units.
const MAX_LENGTH: usize = 2048;
const MIN_LENGTH: usize = 10;
/// What a trigram that a language doesn't have counts.
const MAX_DIFFERENCE: i64 = 300;

/// The most likely language of a text, among the 82 with most speakers. The same as `franc` of `franc-min`, with `None`
/// for its `und`: the text is too short or has no letters.
pub fn detect(text: &str) -> Option<&'static str> {
    Detector::new().detect(text)
}

/// The languages a [`Detector`] knows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Languages {
    /// 82 languages, those with 8 million speakers or more: the package `franc-min`.
    #[default]
    Min,
    /// 187 languages, those with a million speakers or more: the package `franc`.
    #[cfg(feature = "common")]
    Common,
    /// 414 languages: the package `franc-all`.
    #[cfg(feature = "all")]
    All,
}

/// How to detect: which languages, and in how long a text.
#[derive(Clone, Debug)]
pub struct Detector {
    languages: Languages,
    only: Vec<String>,
    ignore: Vec<String>,
    min_length: usize,
}

impl Default for Detector {
    fn default() -> Self {
        Detector {
            languages: Languages::default(),
            only: Vec::new(),
            ignore: Vec::new(),
            min_length: MIN_LENGTH,
        }
    }
}

impl Detector {
    /// The 82 languages with most speakers, in texts of 10 characters or more.
    pub fn new() -> Self {
        Self::default()
    }

    /// Detects among other languages.
    pub fn languages(mut self, languages: Languages) -> Self {
        self.languages = languages;
        self
    }

    /// Detects only these languages. Without any, all of them.
    pub fn only<T: Into<String>>(mut self, codes: impl IntoIterator<Item = T>) -> Self {
        self.only = codes.into_iter().map(Into::into).collect();
        self
    }

    /// Never answers these languages.
    pub fn ignore<T: Into<String>>(mut self, codes: impl IntoIterator<Item = T>) -> Self {
        self.ignore = codes.into_iter().map(Into::into).collect();
        self
    }

    /// Shorter texts have no answer. In UTF-16 units, as JavaScript counts: most characters are one, an emoji two.
    pub fn min_length(mut self, units: usize) -> Self {
        self.min_length = units;
        self
    }

    /// The most likely language, or `None` if it can't tell.
    pub fn detect(&self, text: &str) -> Option<&'static str> {
        self.detect_all(text).first().map(|(code, _)| *code)
    }

    /// Every language the text may be in, the most likely first, from 1 (the best one) down. They all share the script
    /// that most of the text is written in. Empty if it can't tell.
    pub fn detect_all(&self, text: &str) -> Vec<(&'static str, f64)> {
        let mut units: Vec<u16> = text.encode_utf16().collect();
        if units.is_empty() || units.len() < self.min_length {
            return Vec::new();
        }
        units.truncate(MAX_LENGTH);
        // The cut may leave half a character.
        let text = String::from_utf16_lossy(&units);
        let Some(script) = Model::of(self.languages).script_of(&text) else {
            return Vec::new();
        };
        // Some scripts are of one language.
        if script.languages.is_empty() {
            let alone = Some(script.name).filter(|code| self.allows(code));
            return alone.map(|code| (code, 1.0)).into_iter().collect();
        }
        let trigrams = trigrams(&text);
        let total: i64 = trigrams.len() as i64 * MAX_DIFFERENCE;
        let mut distances = vec![total; script.languages.len()];
        for (trigram, times) in &trigrams {
            for (language, place) in script.places(trigram) {
                distances[*language as usize] +=
                    (times - i64::from(*place) - 1).abs() - MAX_DIFFERENCE;
            }
        }
        let mut found: Vec<(&str, i64)> = script.languages.iter().copied().zip(distances).collect();
        found.retain(|(code, _)| self.allows(code));
        found.sort_by_key(|(_, distance)| *distance);
        let Some((_, best)) = found.first().copied() else {
            return Vec::new();
        };
        let worst = units.len() as i64 * MAX_DIFFERENCE - best;
        let score = |distance: i64| match worst {
            0 => 0.0,
            worst => 1.0 - (distance - best) as f64 / worst as f64,
        };
        found
            .into_iter()
            .map(|(code, distance)| (code, score(distance)))
            .collect()
    }

    fn allows(&self, code: &str) -> bool {
        (self.only.is_empty() || self.only.iter().any(|c| c == code))
            && !self.ignore.iter().any(|c| c == code)
    }
}

/// How many times each three letters come up, without digits, signs or capitals.
fn trigrams(text: &str) -> HashMap<[u16; 3], i64> {
    let is_gap = |c: char| {
        ('!'..='@').contains(&c) || c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}')
    };
    let words: Vec<&str> = text.split(is_gap).filter(|word| !word.is_empty()).collect();
    let clean = format!(" {} ", words.join(" ").to_lowercase());
    let units: Vec<u16> = clean.encode_utf16().collect();
    let mut trigrams = HashMap::new();
    for three in units.windows(3) {
        *trigrams.entry([three[0], three[1], three[2]]).or_default() += 1;
    }
    trigrams
}

/// The examples of the README.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;

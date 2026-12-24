//! What each language looks like: its 300 most used trigrams, in order. Written by tools/generate.js.
use crate::Languages;
use std::collections::HashMap;
use std::sync::OnceLock;

pub struct Model(Vec<Script>);

pub struct Script {
    /// A language's code when only that one is written with it.
    pub name: &'static str,
    ranges: Vec<(u32, u32)>,
    /// Empty when only one is written with it.
    pub languages: Vec<&'static str>,
    models: Vec<&'static str>,
    index: OnceLock<Index>,
}

/// For each trigram, the languages that have it and its place among theirs.
type Index = HashMap<[u16; 3], Vec<(u16, u16)>>;

impl Model {
    pub fn of(languages: Languages) -> &'static Self {
        macro_rules! model {
            ($file:literal) => {{
                static MODEL: OnceLock<Model> = OnceLock::new();
                MODEL.get_or_init(|| Model::read(include_str!(concat!("../data/", $file))))
            }};
        }
        match languages {
            Languages::Min => model!("min.txt"),
            #[cfg(feature = "common")]
            Languages::Common => model!("common.txt"),
            #[cfg(feature = "all")]
            Languages::All => model!("all.txt"),
        }
    }

    fn read(data: &'static str) -> Self {
        let mut scripts: Vec<Script> = Vec::new();
        for line in data.lines() {
            let (name, rest) = line.split_once(' ').unwrap_or((line, ""));
            if let ("script", Some((name, ranges))) = (name, rest.split_once(' ')) {
                scripts.push(Script {
                    name,
                    ranges: ranges.split(',').filter_map(range).collect(),
                    languages: Vec::new(),
                    models: Vec::new(),
                    index: OnceLock::new(),
                });
            } else if let Some(script) = scripts.last_mut() {
                script.languages.push(name);
                script.models.push(rest);
            }
        }
        Model(scripts)
    }

    /// The script most of a text is written in; the first one if there are two.
    pub fn script_of(&self, text: &str) -> Option<&Script> {
        let mut best = (0, None);
        for script in &self.0 {
            let count = text.chars().filter(|c| script.has(*c)).count();
            if count > best.0 {
                best = (count, Some(script));
            }
        }
        best.1
    }
}

fn range(text: &str) -> Option<(u32, u32)> {
    let (first, last) = text.split_once('-').unwrap_or((text, text));
    let number = |text| u32::from_str_radix(text, 16).ok();
    Some((number(first)?, number(last)?))
}

impl Script {
    fn has(&self, c: char) -> bool {
        let c = u32::from(c);
        let after = self.ranges.partition_point(|(_, last)| *last < c);
        self.ranges.get(after).is_some_and(|(first, _)| *first <= c)
    }

    pub fn places(&self, trigram: &[u16; 3]) -> &[(u16, u16)] {
        let index = self.index.get_or_init(|| self.read_index());
        index.get(trigram).map_or(&[], Vec::as_slice)
    }

    fn read_index(&self) -> Index {
        let mut index = Index::new();
        for (language, model) in self.models.iter().enumerate() {
            for (place, trigram) in model.split('|').enumerate() {
                let mut units = trigram.encode_utf16();
                let mut next = || units.next().unwrap_or_default();
                let languages = index.entry([next(), next(), next()]).or_default();
                // A repeated one counts where it is first.
                if languages
                    .last()
                    .is_none_or(|(last, _)| usize::from(*last) != language)
                {
                    languages.push((language as u16, place as u16));
                }
            }
        }
        index
    }
}

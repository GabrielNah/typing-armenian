//! armtype-core: type Armenian with Latin letters.
//!
//! Pipeline for one word:
//! 1. Rules ([`rules::RULES`]) give every possible Armenian reading of the
//!    Latin input, each with a cost (0 = usual reading).
//! 2. Readings are walked against a dictionary trie ([`Dictionary`]), so only
//!    readings that are real words (or prefixes of real words) survive.
//! 3. Candidates are ranked by `ln(freq) - COST_WEIGHT * cost`.
//! 4. If nothing matches, the cheapest rule reading is the fallback.

pub mod dict;
pub mod rules;

pub use dict::{Dictionary, NodeId};
use rules::{is_word_byte, RULES};
use std::collections::HashMap;

const COST_WEIGHT: f32 = 2.0;
const FALLBACK_PENALTY: f32 = 1.0;
const COMPLETION_PENALTY: f32 = 3.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A dictionary word that matches the whole input.
    Exact,
    /// A dictionary word that starts with a reading of the input.
    Completion,
    /// Plain rule-based reading, not in the dictionary.
    Fallback,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    pub text: String,
    pub score: f32,
    pub kind: Kind,
}

#[derive(Debug, Clone)]
pub struct Options {
    /// `?` → `՞` on the stressed (last) vowel, `.` → `։` at sentence end.
    pub armenian_punctuation: bool,
    /// Readings costing more than this are dropped.
    pub max_cost: u8,
}

impl Default for Options {
    fn default() -> Self {
        Self { armenian_punctuation: true, max_cost: 4 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Case {
    Lower,
    Title,
    Upper,
}

pub struct Engine {
    dict: Dictionary,
    pub options: Options,
}

#[cfg(feature = "embedded-dict")]
static EMBEDDED_TSV: &str = include_str!("../../../data/words.tsv");

#[cfg(feature = "embedded-dict")]
impl Default for Engine {
    fn default() -> Self {
        Self::new(Dictionary::from_tsv(EMBEDDED_TSV))
    }
}

impl Engine {
    pub fn new(dict: Dictionary) -> Self {
        Self { dict, options: Options::default() }
    }

    pub fn dictionary(&self) -> &Dictionary {
        &self.dict
    }

    /// Ranked candidates for one Latin word (best first).
    pub fn suggest(&self, latin: &str, limit: usize) -> Vec<Candidate> {
        self.rank(latin, limit, true)
    }

    fn rank(&self, latin: &str, limit: usize, completions: bool) -> Vec<Candidate> {
        if latin.is_empty() || limit == 0 {
            return Vec::new();
        }
        if !latin.bytes().all(is_word_byte) {
            return vec![Candidate { text: latin.to_string(), score: 0.0, kind: Kind::Fallback }];
        }
        let case = detect_case(latin);
        let input = latin.to_ascii_lowercase().into_bytes();

        // 1+2: dictionary-guided search.
        let mut exact: HashMap<String, u8> = HashMap::new();
        let mut seeds: HashMap<String, (NodeId, u8)> = HashMap::new();
        let mut buf = String::new();
        self.search(&input, 0, self.dict.root(), 0, &mut buf, &mut exact, &mut seeds);

        // 3: score.
        let mut out: Vec<Candidate> = Vec::new();
        for (text, cost) in &exact {
            let f = self.dict.freq(text) as f32;
            out.push(Candidate {
                text: text.clone(),
                score: f.ln() - COST_WEIGHT * *cost as f32,
                kind: Kind::Exact,
            });
        }
        if completions && input.len() >= 2 {
            for (prefix, (node, cost)) in &seeds {
                for (suffix, f) in self.dict.completions(*node, limit) {
                    out.push(Candidate {
                        text: format!("{prefix}{suffix}"),
                        score: (f as f32).ln() - COST_WEIGHT * *cost as f32 - COMPLETION_PENALTY,
                        kind: Kind::Completion,
                    });
                }
            }
        }

        // 4: fallback.
        let (fb, fb_cost) = self.fallback(&input);
        if !exact.contains_key(&fb) {
            out.push(Candidate {
                text: fb,
                score: -COST_WEIGHT * fb_cost as f32 - FALLBACK_PENALTY,
                kind: Kind::Fallback,
            });
        }

        out.sort_by(|a, b| b.score.total_cmp(&a.score));
        let mut seen = std::collections::HashSet::new();
        out.retain(|c| seen.insert(c.text.clone()));
        out.truncate(limit);
        for c in &mut out {
            c.text = apply_case(&c.text, case);
        }
        out
    }

    /// Best full-word conversion (never a completion).
    pub fn convert_word(&self, latin: &str) -> String {
        self.rank(latin, 1, false)
            .into_iter()
            .next()
            .map(|c| c.text)
            .unwrap_or_else(|| latin.to_string())
    }

    /// Convert free text. Latin words become Armenian; everything else
    /// (spaces, digits, already-Armenian text) is kept.
    pub fn convert_text(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len() * 2);
        // Byte range in `out` of the last converted word, and whether only
        // spaces were written since.
        let mut last_word: Option<(usize, usize)> = None;
        let mut adjacent = false;
        let mut only_spaces_since = false;

        let bytes = text.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            let b = bytes[i];
            if is_word_byte(b) {
                let start = i;
                while i < bytes.len() && is_word_byte(bytes[i]) {
                    i += 1;
                }
                let s = out.len();
                out.push_str(&self.convert_word(&text[start..i]));
                last_word = Some((s, out.len()));
                adjacent = true;
                only_spaces_since = true;
                continue;
            }
            let ch = text[i..].chars().next().unwrap();
            let len = ch.len_utf8();
            let p = self.options.armenian_punctuation;
            if p && ch == '?' && only_spaces_since {
                if let Some((s, _)) = last_word {
                    let trimmed = out.trim_end_matches(' ').len();
                    out.truncate(trimmed);
                    insert_question_mark(&mut out, s);
                    last_word = None;
                    adjacent = false;
                    only_spaces_since = false;
                    i += len;
                    continue;
                }
            }
            if p && ch == '.' && adjacent {
                let next = text[i + len..].chars().next();
                if next.map_or(true, |c| c.is_whitespace()) {
                    out.push('։');
                    adjacent = false;
                    only_spaces_since = false;
                    i += len;
                    continue;
                }
            }
            out.push(ch);
            adjacent = false;
            if ch != ' ' {
                only_spaces_since = false;
            }
            i += len;
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn search(
        &self,
        input: &[u8],
        pos: usize,
        node: NodeId,
        cost: u8,
        buf: &mut String,
        exact: &mut HashMap<String, u8>,
        seeds: &mut HashMap<String, (NodeId, u8)>,
    ) {
        if pos == input.len() {
            if self.dict.freq_at(node) > 0 {
                let e = exact.entry(buf.clone()).or_insert(cost);
                *e = (*e).min(cost);
            }
            let e = seeds.entry(buf.clone()).or_insert((node, cost));
            e.1 = e.1.min(cost);
            return;
        }
        for rule in RULES {
            let c = cost + rule.cost;
            if c > self.options.max_cost || !rule.applies(input, pos) {
                continue;
            }
            if let Some(next) = self.dict.step_str(node, rule.armenian) {
                let mark = buf.len();
                buf.push_str(rule.armenian);
                self.search(input, pos + rule.latin.len(), next, c, buf, exact, seeds);
                buf.truncate(mark);
            }
        }
    }

    /// Cheapest rule reading (ties: fewer, longer matches).
    fn fallback(&self, input: &[u8]) -> (String, u8) {
        let n = input.len();
        // best[i] = (cost, pieces, text) for input[..i]
        let mut best: Vec<Option<(u8, u16, String)>> = vec![None; n + 1];
        best[0] = Some((0, 0, String::new()));
        for i in 0..n {
            let Some((cost, pieces, text)) = best[i].clone() else { continue };
            let mut matched = false;
            for rule in RULES {
                if !rule.applies(input, i) {
                    continue;
                }
                matched = true;
                let j = i + rule.latin.len();
                let cand = (cost + rule.cost, pieces + 1);
                if best[j].as_ref().map_or(true, |b| cand < (b.0, b.1)) {
                    best[j] = Some((cand.0, cand.1, format!("{text}{}", rule.armenian)));
                }
            }
            if !matched {
                let cand = (cost, pieces + 1);
                if best[i + 1].as_ref().map_or(true, |b| cand < (b.0, b.1)) {
                    best[i + 1] = Some((cand.0, cand.1, format!("{text}{}", input[i] as char)));
                }
            }
        }
        let (c, _, t) = best[n].take().unwrap_or_default();
        (t, c)
    }
}

fn detect_case(latin: &str) -> Case {
    let letters: Vec<char> = latin.chars().filter(|c| c.is_ascii_alphabetic()).collect();
    match letters.first() {
        Some(f) if f.is_ascii_uppercase() => {
            if letters.len() > 1 && letters.iter().all(|c| c.is_ascii_uppercase()) {
                Case::Upper
            } else {
                Case::Title
            }
        }
        _ => Case::Lower,
    }
}

/// Uppercase one Armenian letter (`և` has no single uppercase form).
pub fn armenian_upper(c: char) -> String {
    match c {
        'ա'..='ֆ' => char::from_u32(c as u32 - 0x30).unwrap().to_string(),
        'և' => "ԵՎ".to_string(),
        _ => c.to_uppercase().collect(),
    }
}

fn apply_case(s: &str, case: Case) -> String {
    match case {
        Case::Lower => s.to_string(),
        Case::Upper => s.chars().map(armenian_upper).collect(),
        Case::Title => {
            let mut it = s.chars();
            match it.next() {
                Some('և') => format!("Եվ{}", it.as_str()),
                Some(f) => format!("{}{}", armenian_upper(f), it.as_str()),
                None => String::new(),
            }
        }
    }
}

fn is_armenian_vowel(c: char) -> bool {
    matches!(c, 'ա' | 'ե' | 'է' | 'ը' | 'ի' | 'ո' | 'օ' | 'ւ' | 'Ա' | 'Ե' | 'Է' | 'Ը' | 'Ի' | 'Ո' | 'Օ' | 'Ւ')
}

/// Put `՞` after the last vowel of the word starting at byte `start`.
fn insert_question_mark(out: &mut String, start: usize) {
    let pos = out[start..]
        .char_indices()
        .filter(|(_, c)| is_armenian_vowel(*c))
        .last()
        .map(|(i, c)| start + i + c.len_utf8())
        .unwrap_or(out.len());
    out.insert(pos, '՞');
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine() -> Engine {
        Engine::new(Dictionary::from_tsv(
            "է 992\nես 496\nինչ 300\nկա 200\nչկա 50\nէս 40\nոչ 169\nոր 361\nերևան 30\nհայեր 20\nընկեր 25\nթե 166\nտես 30\nօր 50\nճաշ 10\nչաշ 1",
        ))
    }

    #[test]
    fn example_sentence() {
        assert_eq!(engine().convert_text("ape inch ka chka ?"), "ապե ինչ կա չկա՞");
    }

    #[test]
    fn dictionary_disambiguates() {
        let e = engine();
        assert_eq!(e.convert_word("e"), "է");
        assert_eq!(e.convert_word("es"), "ես");
        assert_eq!(e.convert_word("voch"), "ոչ");
        assert_eq!(e.convert_word("vor"), "որ");
        assert_eq!(e.convert_word("erevan"), "երևան");
        assert_eq!(e.convert_word("hayer"), "հայեր");
        assert_eq!(e.convert_word("ynker"), "ընկեր");
        assert_eq!(e.convert_word("te"), "թե");
        assert_eq!(e.convert_word("or"), "օր");
        assert_eq!(e.convert_word("chash"), "ճաշ");
    }

    #[test]
    fn fallback_when_unknown() {
        let e = engine();
        assert_eq!(e.convert_word("barev"), "բարև");
        assert_eq!(e.convert_word("shnorhakalutyun"), "շնորհակալություն");
    }

    #[test]
    fn completions_never_hide_conversion() {
        // "ch" has many completions; the word itself must still convert.
        let e = Engine::new(Dictionary::from_tsv("չկա 50\nչկան 40\nչկար 30\nչէ 20"));
        assert_eq!(e.convert_word("chq"), "չք");
    }

    #[test]
    fn case_is_kept() {
        let e = engine();
        assert_eq!(e.convert_word("Erevan"), "Երևան");
        assert_eq!(e.convert_word("INCH"), "ԻՆՉ");
        assert_eq!(e.convert_word("Ev"), "Եվ");
    }

    #[test]
    fn punctuation() {
        let e = engine();
        assert_eq!(e.convert_text("inch ka?"), "ինչ կա՞");
        assert_eq!(e.convert_text("es em. du?"), "ես եմ։ դու՞");
        assert_eq!(e.convert_text("3.5 ?"), "3.5 ?");
        assert_eq!(e.convert_text("barev, Ara!"), "բարև, Արա!");
    }

    #[test]
    fn completions() {
        let e = engine();
        let s = e.suggest("yer", 5);
        assert!(s.iter().any(|c| c.text == "երևան" && c.kind == Kind::Completion), "{s:?}");
    }

    #[test]
    fn non_latin_passthrough() {
        assert_eq!(engine().convert_text("Բարև inch ka"), "Բարև ինչ կա");
    }
}

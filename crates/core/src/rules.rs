//! Latin → Armenian transliteration rules.
//!
//! Each rule maps a lowercase Latin sequence to an Armenian output with a
//! cost. Cost 0 = the usual reading, higher = less likely alternative.
//! Ambiguity (e→ե/է, t→տ/թ, ...) is expressed as several rules for the same
//! Latin sequence; the dictionary picks between them.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ctx {
    /// Anywhere in the word.
    Any,
    /// Only at the start of a word.
    Initial,
    /// Only after the start of a word.
    Medial,
}

#[derive(Debug, Clone, Copy)]
pub struct Rule {
    pub latin: &'static str,
    pub armenian: &'static str,
    pub cost: u8,
    pub ctx: Ctx,
}

const fn r(latin: &'static str, armenian: &'static str, cost: u8, ctx: Ctx) -> Rule {
    Rule { latin, armenian, cost, ctx }
}

use Ctx::*;

/// The rule table, based on the common informal "translit" used in chats.
pub static RULES: &[Rule] = &[
    // --- common suffixes (fallback quality) ---
    r("tyun", "թյուն", 0, Medial),
    // --- digraphs / trigraphs ---
    r("yev", "և", 0, Any),
    r("ev", "և", 0, Any),
    r("ye", "ե", 0, Initial),
    r("ye", "ե", 1, Medial),
    r("vo", "ո", 0, Initial),
    r("dz", "ձ", 0, Any),
    r("gh", "ղ", 0, Any),
    r("kh", "խ", 0, Any),
    r("zh", "ժ", 0, Any),
    r("sh", "շ", 0, Any),
    r("ch", "չ", 0, Any),
    r("ch", "ճ", 1, Any),
    r("ts", "ց", 0, Any),
    r("ts", "ծ", 1, Any),
    r("tz", "ծ", 0, Any),
    r("th", "թ", 0, Any),
    r("ph", "փ", 0, Any),
    r("rr", "ռ", 0, Any),
    r("ou", "ու", 1, Any),
    r("oo", "ու", 2, Any),
    // --- single letters ---
    r("a", "ա", 0, Any),
    r("b", "բ", 0, Any),
    r("c", "ց", 0, Any),
    r("c", "ծ", 2, Any),
    r("c", "չ", 2, Any),
    r("d", "դ", 0, Any),
    r("e", "ե", 0, Any),
    r("e", "է", 1, Any),
    r("f", "ֆ", 0, Any),
    r("g", "գ", 0, Any),
    r("h", "հ", 0, Any),
    r("i", "ի", 0, Any),
    r("j", "ջ", 0, Any),
    r("j", "ժ", 1, Any),
    r("k", "կ", 0, Any),
    r("k", "ք", 1, Any),
    r("l", "լ", 0, Any),
    r("m", "մ", 0, Any),
    r("n", "ն", 0, Any),
    r("o", "օ", 0, Initial),
    r("o", "ո", 1, Initial),
    r("o", "ո", 0, Medial),
    r("o", "օ", 1, Medial),
    r("p", "պ", 0, Any),
    r("p", "փ", 1, Any),
    r("q", "ք", 0, Any),
    r("r", "ր", 0, Any),
    r("r", "ռ", 1, Any),
    r("s", "ս", 0, Any),
    r("t", "տ", 0, Any),
    r("t", "թ", 1, Any),
    r("u", "ու", 0, Any),
    r("v", "վ", 0, Any),
    r("w", "վ", 0, Any),
    r("w", "ու", 1, Any),
    r("x", "խ", 0, Any),
    r("y", "յ", 0, Any),
    r("y", "ը", 1, Any),
    r("z", "զ", 0, Any),
    r("@", "ը", 0, Any),
];

impl Rule {
    #[inline]
    pub fn applies(&self, input: &[u8], pos: usize) -> bool {
        let ctx_ok = match self.ctx {
            Any => true,
            Initial => pos == 0,
            Medial => pos > 0,
        };
        ctx_ok && input[pos..].starts_with(self.latin.as_bytes())
    }
}

/// Characters that can be part of a transliterated word.
#[inline]
pub fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'@'
}

# typing-armenian — progress

Goal: type Armenian in Latin letters ("ape inch ka chka?") → get Armenian script ("ապե ինչ կա չկա՞"), system‑wide, toggleable, on iOS, Android, Windows, macOS, Linux. Stack: JavaScript, Rust where native is needed.

## Status
- [x] Repo initialized, remote `origin` = git@github.com:GabrielNah/typing-armenian.git (SSH over port 443)
- [x] Initial research (below)
- [~] Architecture decisions: core = Rust crate; desktop = Rust tray app + global hook + hotkey toggle; smartness = rules + dictionary ranking + suggestion bar. Build-vs-Keyman: (a) own apps everywhere — chosen for learning value.
- [x] Rust toolchain installed (rustup, minimal profile, `--no-modify-path`: use `~/.cargo/bin/cargo` or add it to PATH yourself)
- [x] Core engine v0 (`crates/core`, crate `armtype-core`) — 8 tests passing
- [x] CLI (`crates/cli`, binary `armtype`): `armtype ape inch ka chka ?` → `ապե ինչ կա չկա՞`; `armtype -s word` shows ranked suggestions
- [x] Word-list builder (`tools/wordfreq`)
- [ ] Bigger dictionary from Armenian Wikipedia (in progress)
- [ ] Platform shells

## Layout
```
crates/core     armtype-core: rules + dictionary trie + ranking + text conversion
crates/cli      armtype: CLI for testing
tools/wordfreq  builds data/words.tsv from corpora
data/words.tsv  embedded word list (word<TAB>count)
```

## How the engine works
1. `rules.rs`: Latin → Armenian rules with a cost (0 = usual reading, e.g. `t`→տ 0, `t`→թ 1). Context: word-initial/medial (`o`→օ at start, ո inside; `vo`→ո at start; `ye`→ե).
2. `dict.rs`: Armenian words in a trie with frequencies; each node stores the best frequency in its subtree (fast top-k completions).
3. `lib.rs` `Engine::suggest`: depth-first walk of all rule readings *through the trie* (dead readings pruned at once), score = `ln(freq) − 2·cost`. Completions get −3, rule-only fallback gets −1.
4. `convert_text`: converts Latin words, keeps everything else; keeps case (`Erevan`→`Երևան`); `?` after a word → `՞` after its last vowel; `.` after a word at sentence end → `։`.

## Data
- `data/words.tsv` currently = hermitdave/FrequencyWords `hy_full` (OpenSubtitles 2018, ~6.9k words). Content licence **CC BY-SA 4.0** (code MIT) → attribution needed; share-alike applies to the word list.

## Research notes
**What people actually do**
- Informal "translit" (Latin‑letter Armenian) is widespread: people typed Armenian in Latin on phones before Unicode Armenian fonts were common (~2010); some institutions still send Latin SMS.
- Common digraphs used by input methods: `zh dz gh tw sh vo ch rr` (+ typical `kh/x`→խ, `ts`→ց, `j`→ջ, `u`→ու, `@`/`y`→ը). Digraphs are ambiguous (e.g. `sh` = շ or ս+հ, `e` = ե or է, `o` = ո or օ, `r` = ր or ռ, `ch` = չ or ճ, `t` = տ or թ, `p` = պ or փ, `k` = կ or ք) → a pure rule table can't be correct everywhere.
- Existing products:
  - Gboard has an "Armenian (Transliteration)" language option (Android/iOS).
  - iOS: KitKeys Armenian (translit mode + word suggestions); users complain about switching EN↔HY.
  - Web: translit.cc/am, lexilogos converters (rule‑based).
  - npm: `armenian-transliteration` package exists (profiles incl. latin).
  - Keyman (SIL): one keyboard definition runs on Windows/macOS/Linux/iOS/Android/web, supports predictive "lexical models" from a word list + frequencies.

**"Smart" = the hard part**
- Rule table gives candidates; ambiguity is resolved by ranking candidates against an Armenian word‑frequency list (dictionary lookup per word, like Google Input Tools). Needs an Armenian corpus/wordlist (e.g. from Wikipedia dumps / open frequency lists).

## Open decisions (owner: Gabriel)
1. Build vs. leverage: (a) own apps everywhere, (b) Keyman keyboard + lexical model (all platforms nearly free, less control), (c) hybrid.
2. Core engine language: Rust crate (→ WASM for JS, UniFFI for Swift/Kotlin, native for desktop) vs. pure JS.
3. Mobile shells: iOS keyboard extension must be Swift/ObjC entry; Android IME must be Kotlin/Java `InputMethodService` entry — thin native shell is unavoidable, logic can be Rust.
4. Desktop: real IME per OS (Windows TSF, macOS InputMethodKit, Linux IBus/Fcitx5) vs. one Rust tray app with global keyboard hook + hotkey toggle (simpler, hackier).
5. Smartness level: rules only → rules + dictionary ranking → suggestion bar.

## Environment
- Node 20 available; Rust toolchain NOT installed.
- Port 22 to github.com times out (blocked on this network); SSH key works via `ssh.github.com:443`. Remote URL set to `ssh://git@ssh.github.com:443/...` (repo-local).

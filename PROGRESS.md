# typing-armenian — progress

Goal: type Armenian in Latin letters ("ape inch ka chka?") → get Armenian script ("ապե ինչ կա չկա՞"), system‑wide, toggleable, on iOS, Android, Windows, macOS, Linux. Stack: JavaScript, Rust where native is needed.

## Status
- [x] Repo initialized, remote `origin` = git@github.com:GabrielNah/typing-armenian.git (SSH over port 443)
- [x] Initial research (below)
- [x] Architecture decisions — see Decision log
- [x] Rust toolchain installed (rustup, minimal profile, `--no-modify-path`: use `~/.cargo/bin/cargo` or add it to PATH yourself)
- [x] Core engine v0 (`crates/core`, crate `armtype-core`) — 8 tests passing
- [x] CLI (`crates/cli`, binary `armtype`): `armtype ape inch ka chka ?` → `ապե ինչ կա չկա՞`; `armtype -s word` shows ranked suggestions
- [x] Word-list builder (`tools/wordfreq`)
- [x] Dictionary: 150k words from Armenian Wikipedia + subtitles (`data/README.md`); 11 tests passing (incl. real-dictionary sentences)
- [ ] Linux: IBus engine (D6)
- [ ] Windows/macOS: tray app (D3)
- [ ] Android IME, iOS keyboard extension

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
- `data/words.tsv`: top 150k words, Armenian Wikipedia counts (weight 1) + OpenSubtitles list from FrequencyWords (weight 3, conversational). Both CC BY-SA 4.0 → the word list is CC BY-SA 4.0 (code stays MIT). Details + rebuild commands in `data/README.md`.
- Cost: 3 MB file, binary 3.6 MB, startup 0.1 s, ~28 MB RAM (OK for desktop; may need a compact format for iOS keyboard memory limits).
- Known limits: `?` mark goes on the word right before `?` (real Armenian puts ՞ on the question word, e.g. քանի՞); words absent from the list fall back to rules.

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

## Bug log
- `3e2d1fb` was pushed with a failing test: `convert_word` took the top‑8 suggestions and skipped completions; with a big dictionary all 8 could be completions, so the word stayed Latin (`ape` → `ape`). Fixed: conversion ranks without completions. Regression test added. Lesson: commit only after `cargo test` passes (the commit command had been chained after a `grep`, which hid the failure).

## Decision log
Each entry: the problem, every option considered, what was chosen, by whom, and why.

### D1. Build our own apps vs. reuse Keyman — chosen: (a) own apps — by Claude (asked to pick the most educational)
- (a) **Own apps everywhere**: our engine + our own keyboard/IME shell per platform. Full control (ranking, suggestion bar, UX), most work, most learning.
- (b) **Keyman** (SIL, open source): write one keyboard file (`.kmn`) + a word list; Keyman's apps run it on Windows/macOS/Linux/iOS/Android/web. Least work, but logic limited to Keyman's rule language and its prediction model; users must install Keyman.
- (c) **Hybrid**: Keyman for platforms we don't care about, own apps for the rest.
- Why (a): goal is learning how input methods work on every OS, and the dictionary-ranking engine is ours to tune.

### D2. Core engine language — chosen: Rust crate — by Gabriel
- (a) **Rust**, one crate reused everywhere: desktop natively, web/JS via WebAssembly (`wasm-bindgen`), Android/iOS via generated bindings (UniFFI → Kotlin/Swift).
- (b) **Pure JavaScript**: easy on web, but mobile keyboards and desktop hooks would need a JS runtime embedded (heavy, iOS keyboards have tight memory limits ~48–70 MB).

### D3. Desktop approach — chosen: tray app + global keyboard hook (Win/macOS) — by Gabriel; Linux revised in D6
- (a) **Native IME per OS**: Windows TSF (Text Services Framework, COM, C++/Rust), macOS InputMethodKit (Objective‑C/Swift bundle), Linux IBus/Fcitx5. Correct, works in every app, OS shows candidate windows; three very different codebases.
- (b) **One Rust tray app**: listens to keystrokes system‑wide, when a word ends it erases the Latin letters (backspaces) and types the Armenian text; hotkey toggles on/off. One codebase, simpler; hackier (visible rewrite, can confuse some apps, needs Accessibility permission on macOS, no native candidate window).

### D4. Smartness level — chosen: rules + dictionary ranking + suggestion bar — by Gabriel
- (a) rules only (ambiguous letters always wrong somewhere), (b) + dictionary ranking per word, (c) + suggestion bar with alternatives/completions.

### D5. Remote access — chosen: SSH over port 443 — by Gabriel
- Port 22 to github.com is blocked on this network; GitHub also serves SSH on `ssh.github.com:443`. Set only in this repo's remote URL (no global SSH config change). Alternative was HTTPS + token.

### D6. Linux desktop on Wayland — chosen: (a) IBus engine in Rust — by Claude (delegated)
- Problem: Gabriel's machine runs GNOME on **Wayland**. Wayland forbids apps from reading global keystrokes or typing into other apps (security design), so D3(b) cannot work there (only inside XWayland apps).
- (a) **IBus engine in Rust**: IBus is GNOME's built‑in input‑method framework. Our program registers as an IBus engine over D‑Bus (Rust crate `zbus`), receives keys, shows Latin as *preedit* (underlined text), and a *lookup table* (GNOME's own candidate popup = the suggestion bar for free). Works on Wayland and X11, in every app. User picks it in Settings → Keyboard → Input Sources; toggle with Super+Space.
- (b) **evdev + uinput**: read the physical keyboard device (`/dev/input/*`) and inject keys via a virtual keyboard. Works under Wayland but needs root or the `input` group; uinput sends key codes, not characters, so Armenian must be typed via the Ctrl+Shift+U hex trick — fragile, layout‑dependent.
- (c) **Tray app only on X11**: Gabriel's own session wouldn't work.
- (d) **Fcitx5 addon**: like (a) but for Fcitx5 (popular on KDE); C++ plugin API, not default on GNOME.
- Why (a): only option that is correct on Gabriel's actual system, gives the suggestion bar natively, and stays in Rust. Windows/macOS keep D3(b).

### Pending
- Desktop overlay for suggestions on Windows/macOS tray app (no native candidate window there).

## Environment
- Node 20 available; Rust toolchain NOT installed.
- Port 22 to github.com times out (blocked on this network); SSH key works via `ssh.github.com:443`. Remote URL set to `ssh://git@ssh.github.com:443/...` (repo-local).

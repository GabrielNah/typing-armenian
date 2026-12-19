//! Build data/words.tsv.
//!
//!   bzcat hywiki.xml.bz2 | wordfreq count --min 3 > wiki.tsv
//!   wordfreq merge --top 150000 wiki.tsv:1 subs.txt:3 > data/words.tsv
//!
//! `count` extracts Armenian words (lowercased, length >= 2) from stdin.
//! `merge` normalizes each list to frequency-per-million, applies the weight,
//! sums, and writes the top N as integer counts.

use std::collections::HashMap;
use std::io::{self, BufRead, BufWriter, Write};

fn is_armenian_letter(c: char) -> bool {
    matches!(c, '\u{0531}'..='\u{0556}' | '\u{0560}'..='\u{0588}')
}

fn lower(c: char) -> char {
    match c {
        '\u{0531}'..='\u{0556}' => char::from_u32(c as u32 + 0x30).unwrap(),
        _ => c,
    }
}

fn arg_value(args: &[String], name: &str, default: u64) -> u64 {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn write_sorted(counts: HashMap<String, u64>, min: u64, top: usize) {
    let mut v: Vec<_> = counts.into_iter().filter(|(_, c)| *c >= min).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    v.truncate(top);
    let mut out = BufWriter::new(io::stdout().lock());
    for (w, c) in v {
        writeln!(out, "{w}\t{c}").unwrap();
    }
}

fn count(args: &[String]) {
    let min = arg_value(args, "--min", 1);
    let mut counts: HashMap<String, u64> = HashMap::new();
    let mut word = String::new();
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(_) => continue, // skip invalid UTF-8 lines
        }
        for c in line.chars().chain(std::iter::once(' ')) {
            if is_armenian_letter(c) {
                word.push(lower(c));
            } else {
                if word.chars().count() >= 2 {
                    *counts.entry(word.clone()).or_default() += 1;
                }
                word.clear();
            }
        }
    }
    write_sorted(counts, min, usize::MAX);
}

fn merge(args: &[String]) {
    let top = arg_value(args, "--top", 150_000) as usize;
    let mut skip = false;
    let mut total: HashMap<String, f64> = HashMap::new();
    for a in args {
        if skip {
            skip = false;
            continue;
        }
        if a.starts_with("--") {
            skip = true;
            continue;
        }
        let (path, weight) = match a.rsplit_once(':') {
            Some((p, w)) => (p, w.parse::<f64>().expect("weight")),
            None => (a.as_str(), 1.0),
        };
        let text = std::fs::read_to_string(path).expect("read list");
        let mut list = Vec::new();
        let mut sum = 0f64;
        for l in text.lines() {
            let mut it = l.split(|c| c == '\t' || c == ' ');
            let (Some(w), Some(c)) = (it.next(), it.next()) else { continue };
            let Ok(c) = c.trim().parse::<f64>() else { continue };
            let w: String = w.chars().map(lower).collect();
            if !w.chars().all(is_armenian_letter) {
                continue;
            }
            sum += c;
            list.push((w, c));
        }
        for (w, c) in list {
            *total.entry(w).or_default() += c / sum * 1e6 * weight;
        }
    }
    // Scale so the rarest kept words still get count >= 1.
    let counts = total
        .into_iter()
        .map(|(w, f)| (w, ((f * 10.0).round() as u64).max(1)))
        .collect();
    write_sorted(counts, 1, top);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("count") => count(&args[1..]),
        Some("merge") => merge(&args[1..]),
        _ => {
            eprintln!("usage: wordfreq count [--min N] < text\n       wordfreq merge [--top N] file[:weight]...");
            std::process::exit(2);
        }
    }
}

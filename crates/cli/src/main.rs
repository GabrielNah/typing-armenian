//! armtype: command-line front end for armtype-core.
//!
//!   armtype ape inch ka chka ?      convert arguments
//!   echo "barev" | armtype          convert stdin line by line
//!   armtype -s chka                 show ranked suggestions for one word

use armtype_core::Engine;
use std::io::{self, BufRead, Write};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let engine = Engine::default();

    if args.first().map(String::as_str) == Some("-s") {
        for word in &args[1..] {
            println!("{word}:");
            for c in engine.suggest(word, 10) {
                println!("  {:<24} {:>7.2}  {:?}", c.text, c.score, c.kind);
            }
        }
        return;
    }
    if !args.is_empty() {
        println!("{}", engine.convert_text(&args.join(" ")));
        return;
    }
    let stdout = io::stdout();
    let mut out = stdout.lock();
    for line in io::stdin().lock().lines() {
        let line = line.expect("read stdin");
        writeln!(out, "{}", engine.convert_text(&line)).ok();
    }
}

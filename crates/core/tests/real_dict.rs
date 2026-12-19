//! Sentences converted with the embedded dictionary (data/words.tsv).
use armtype_core::Engine;

#[test]
fn everyday_sentences() {
    let e = Engine::default();
    for (latin, armenian) in [
        ("ape inch ka chka ?", "ապե ինչ կա չկա՞"),
        ("barev, vonc es?", "բարև, ոնց ե՞ս"),
        ("es hima tun em gnum", "ես հիմա տուն եմ գնում"),
        ("Erevan@ geghecik kaghaq e.", "Երևանը գեղեցիկ քաղաք է։"),
        ("inch es anum vaghy", "ինչ ես անում վաղը"),
        ("lav, heto kxosenq", "լավ, հետո կխոսենք"),
        ("sirum em qez", "սիրում եմ քեզ"),
        ("inchu ches zangum", "ինչու չես զանգում"),
        ("shnorhakalutyun", "շնորհակալություն"),
        ("hetaqrqir", "հետաքրքիր"),
    ] {
        assert_eq!(e.convert_text(latin), armenian, "input: {latin}");
    }
}

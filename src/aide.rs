//! Aide en ligne intégrée (FR / EN), écrite en Markdown simple.
//! Le même texte sert de base aux documentations PDF.

use crate::lang::{Langue, actuelle};

pub const AIDE_FR: &str = include_str!("../docs/aide_fr.md");
pub const AIDE_EN: &str = include_str!("../docs/aide_en.md");

pub fn texte() -> &'static str {
    match actuelle() {
        Langue::Fr => AIDE_FR,
        Langue::En => AIDE_EN,
    }
}

/// Bloc de l'aide après analyse.
#[derive(Debug, PartialEq, Eq)]
pub enum Bloc<'a> {
    Titre1(&'a str),
    Titre2(&'a str),
    Titre3(&'a str),
    Puce(&'a str),
    Note(&'a str),
    Code(Vec<&'a str>),
    Paragraphe(String),
    Espace,
}

/// Découpe le Markdown en blocs (titres, puces, notes, code, paragraphes).
pub fn analyser(md: &str) -> Vec<Bloc<'_>> {
    let mut blocs = Vec::new();
    let mut para: Vec<&str> = Vec::new();
    let mut code: Option<Vec<&str>> = None;
    let vider = |para: &mut Vec<&str>, blocs: &mut Vec<Bloc<'_>>| {
        if !para.is_empty() {
            blocs.push(Bloc::Paragraphe(para.join(" ")));
            para.clear();
        }
    };
    for ligne in md.lines() {
        if let Some(c) = code.as_mut() {
            if ligne.trim_start().starts_with("```") {
                blocs.push(Bloc::Code(code.take().unwrap_or_default()));
            } else {
                c.push(ligne);
            }
            continue;
        }
        let t = ligne.trim();
        if t.starts_with("```") {
            vider(&mut para, &mut blocs);
            code = Some(Vec::new());
        } else if let Some(x) = t.strip_prefix("### ") {
            vider(&mut para, &mut blocs);
            blocs.push(Bloc::Titre3(x));
        } else if let Some(x) = t.strip_prefix("## ") {
            vider(&mut para, &mut blocs);
            blocs.push(Bloc::Titre2(x));
        } else if let Some(x) = t.strip_prefix("# ") {
            vider(&mut para, &mut blocs);
            blocs.push(Bloc::Titre1(x));
        } else if let Some(x) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
            vider(&mut para, &mut blocs);
            blocs.push(Bloc::Puce(x));
        } else if let Some(x) = t.strip_prefix("> ") {
            vider(&mut para, &mut blocs);
            blocs.push(Bloc::Note(x));
        } else if t.is_empty() {
            vider(&mut para, &mut blocs);
            if !matches!(blocs.last(), Some(Bloc::Espace) | None) {
                blocs.push(Bloc::Espace);
            }
        } else {
            para.push(t);
        }
    }
    vider(&mut para, &mut blocs);
    if let Some(c) = code {
        blocs.push(Bloc::Code(c));
    }
    blocs
}

/// Segments en ligne : (texte, gras, code).
pub fn segments(s: &str) -> Vec<(String, bool, bool)> {
    let mut v = Vec::new();
    let (mut gras, mut code) = (false, false);
    let mut cour = String::new();
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c == '`' {
            if !cour.is_empty() {
                v.push((std::mem::take(&mut cour), gras, code));
            }
            code = !code;
        } else if c == '*' && !code && it.peek() == Some(&'*') {
            it.next();
            if !cour.is_empty() {
                v.push((std::mem::take(&mut cour), gras, code));
            }
            gras = !gras;
        } else {
            cour.push(c);
        }
    }
    if !cour.is_empty() {
        v.push((cour, gras, code));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown() {
        let b = analyser("# T\n\nligne 1\nligne 2\n- puce\n> note\n```\ncode\n```\n## S");
        assert_eq!(b[0], Bloc::Titre1("T"));
        assert_eq!(b[2], Bloc::Paragraphe("ligne 1 ligne 2".into()));
        assert_eq!(b[3], Bloc::Puce("puce"));
        assert_eq!(b[4], Bloc::Note("note"));
        assert_eq!(b[5], Bloc::Code(vec!["code"]));
        assert_eq!(b[6], Bloc::Titre2("S"));
        assert_eq!(
            segments("a **b** `c`"),
            vec![
                ("a ".into(), false, false),
                ("b".into(), true, false),
                (" ".into(), false, false),
                ("c".into(), false, true)
            ]
        );
    }

    #[test]
    fn aides_completes() {
        for md in [AIDE_FR, AIDE_EN] {
            let b = analyser(md);
            assert!(b.len() > 50);
            assert_eq!(md.matches("```").count() % 2, 0);
        }
    }
}

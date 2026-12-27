// SPDX-License-Identifier: MPL-2.0
//! A small, deterministic reader for Whitaker's data, independent of the text being read.
//! The complete WORDS engine has additional rules (enclitics, spelling variants, etc.).
use anyhow::{Result, ensure};
use std::collections::HashMap;
use unicode_normalization::UnicodeNormalization;

type Str = &'static str;
#[derive(Debug, Default)]
pub struct Match {
    pub origin: Option<(usize, Option<(u32, usize)>)>,
    pub head: String,
    pub head_bold: Vec<std::ops::Range<usize>>,
    pub kind: Str,
    pub definition: String,
    pub bold: Vec<std::ops::Range<usize>>,
    pub analyses: Vec<String>,
    pub verbs: Vec<(String, [String; 6])>,
    pub forms: Option<[String; 12]>,
}
pub fn key(text: &str) -> String {
    text.trim()
        .nfd()
        .filter(|&c| c != '\u{304}')
        .flat_map(char::to_lowercase)
        .map(|c| if c == 'j' { 'i' } else { c })
        .collect()
}
struct Rule {
    pos: String,
    class: String,
    variant: String,
    info: Vec<String>,
    stem: usize,
    end: String,
    freq: String,
}
struct Entry {
    stems: [String; 4],
    pos: String,
    class: String,
    variant: String,
    extra: String,
    freq: String,
    meaning: String,
}
pub struct Lexicon {
    uniques: String,
    rules: Vec<Rule>,
    entries: Vec<Entry>,
    index: HashMap<String, Vec<usize>>,
}
impl Lexicon {
    pub fn parse(lines: &str, inflections: &str, uniques: String) -> Result<Self> {
        let rules: Vec<_> = inflections
            .lines()
            .filter_map(|line| {
                let parts: Vec<_> = line.split("--").next()?.split_whitespace().collect();
                let i = match *parts.first()? {
                    "N" | "PRON" => 6,
                    "ADJ" | "NUM" => 7,
                    "V" => 8,
                    "VPAR" => 9,
                    _ => return None,
                };
                let stem = parts.get(i)?.parse::<usize>().ok()?.checked_sub(1)?;
                let n = parts.get(i + 1)?.parse::<usize>().ok()?;
                let end = if n == 0 { "" } else { *parts.get(i + 2)? };
                let freq = *parts.last()?;
                if stem > 3
                    || end.len() != n
                    || !matches!(freq, "A" | "B")
                    || parts[parts.len() - 2] != "X"
                {
                    return None;
                }
                Some(Rule {
                    pos: parts[0].to_owned(),
                    class: parts[1].to_owned(),
                    variant: parts[2].to_owned(),
                    info: parts[3..i].iter().map(|v| v.to_string()).collect(),
                    stem,
                    end: end.into(),
                    freq: freq.into(),
                })
            })
            .collect();
        let mut entries: Vec<Entry> = vec![];
        for line in lines.lines() {
            if line.len() <= 110 {
                continue;
            }
            ensure!(line.as_bytes()[..110].is_ascii(), "Invalid WORDS header");
            let meaning = line[110..].trim();
            if meaning.starts_with('|') {
                let prev = entries
                    .last_mut()
                    .ok_or_else(|| anyhow::anyhow!("Unexpected WORDS continuation"))?;
                prev.meaning.push(' ');
                prev.meaning.push_str(meaning.trim_start_matches('|'));
                continue;
            }
            let stems = std::array::from_fn(|i| line[i * 19..(i + 1) * 19].trim().to_owned());
            let mut tags = line[76..100].split_whitespace();
            let [pos, class, variant, extra] = std::array::from_fn(|_| tags.next().unwrap_or(""));
            if pos == "PACK" {
                continue;
            }
            entries.push(Entry {
                stems,
                pos: pos.into(),
                class: class.into(),
                variant: variant.into(),
                extra: extra.into(),
                freq: line[106..107].into(),
                meaning: meaning.into(),
            });
        }
        let mut index = HashMap::<String, Vec<usize>>::new();
        for (id, e) in entries.iter().enumerate() {
            for (i, stem) in e.stems.iter().enumerate() {
                if (!stem.is_empty() || e.extra == "TO_BE")
                    && stem != "zzz"
                    && !e.stems[..i].contains(stem)
                {
                    index.entry(key(stem)).or_default().push(id);
                }
            }
        }
        ensure!(
            !rules.is_empty() && entries.len() > 1 && !index.is_empty(),
            "Empty WORDS dictionary"
        );
        Ok(Self {
            uniques,
            rules,
            entries,
            index,
        })
    }
}
fn kind(pos: &str) -> Str {
    match pos {
        "N" => "noun",
        "V" => "verb",
        "ADV" => "adverb",
        "PRON" => "pronoun",
        "ADJ" => "adjective",
        "PREP" => "preposition",
        "NUM" => "numeral",
        "CONJ" => "conjunction",
        "INTERJ" => "interjection",
        _ => "other",
    }
}
fn label(s: &str) -> &str {
    match s {
        "NOM" => "nominative",
        "GEN" => "genitive",
        "DAT" => "dative",
        "ACC" => "accusative",
        "ABL" => "ablative",
        "VOC" => "vocative",
        "LOC" => "locative",
        "P" => "plural",
        "S" => "singular",
        "N" => "neuter",
        "F" => "feminine",
        "M" => "masculine",
        "C" => "masc./fem.",
        "IND" => "indicative",
        "SUB" => "subjunctive",
        "IMP" => "imperative",
        "INF" => "infinitive",
        "PPL" => "participle",
        "PRES" => "present",
        "IMPF" => "imperfect",
        "FUT" => "future",
        "PERF" => "perfect",
        "PLUP" => "pluperfect",
        "FUTP" => "future perfect",
        "PASSIVE" => "passive",
        "ACTIVE" => "active",
        "1" => "1st",
        "2" => "2nd",
        "3" => "3rd",
        "X" | "0" | "POS" => "",
        _ => s,
    }
}
// These are searchable terms, never an assertion about the syntax of a sentence.
pub(crate) fn guide_term(word: &str) -> Option<Str> {
    [
        "NOM", "GEN", "DAT", "ACC", "ABL", "VOC", "LOC", "IND", "SUB", "IMP", "INF", "PPL", "PRES",
        "IMPF", "FUT", "PERF", "PLUP", "FUTP", "PASSIVE", "ACTIVE",
    ]
    .into_iter()
    .map(label)
    .find(|&term| term == word)
}
fn describe(info: &[&str]) -> String {
    info.iter()
        .map(|s| label(s))
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
fn applies(r: &Rule, e: &Entry) -> bool {
    (r.pos == e.pos || (r.pos == "VPAR" && e.pos == "V"))
        && (r.class == "0" || r.class == e.class)
        && (r.variant == "0" || r.variant == e.variant)
        && (r.pos != "N"
            || r.info[2] == "X"
            || r.info[2] == e.extra
            || (r.info[2] == "C" && e.extra != "N"))
}
fn analyze(lexicon: &Lexicon, e: &Entry, query: &str) -> Option<Match> {
    let mut m = Match {
        kind: kind(&e.pos),
        ..Default::default()
    };
    if matches!(e.pos.as_str(), "ADV" | "PREP" | "CONJ" | "INTERJ") {
        if key(&e.stems[0]) != query {
            return None;
        }
        if e.pos == "PREP" {
            m.analyses.push(format!("with the {}", label(&e.class)))
        }
    } else {
        let mut table: [String; 12] = Default::default();
        let mut title = None;
        for r in lexicon.rules.iter().filter(|r| applies(r, e)) {
            let stem = &e.stems[r.stem];
            if stem == "zzz" || (stem.is_empty() && e.extra != "TO_BE") {
                continue;
            }
            let form = format!("{stem}{}", r.end);
            let fields = r.info.iter().map(String::as_str).collect::<Vec<_>>();
            let info = fields.as_slice();
            if key(&form) == query {
                // Shared noun endings carry less information than the headword.
                let desc = match info {
                    [case, number, "C" | "X"]
                        if r.pos == "N" && matches!(e.extra.as_str(), "F" | "M" | "N") =>
                    {
                        describe(&[case, number, &e.extra])
                    }
                    _ => describe(info),
                };
                if !desc.is_empty() && !m.analyses.contains(&desc) {
                    m.analyses.push(desc)
                }
            }
            if r.pos == "V"
                && let [tense, voice, mood, person, number] = info
                && matches!(*mood, "IND" | "SUB" | "IMP")
                && let Some(row) = ["1", "2", "3"].iter().position(|v| v == person)
                && matches!(*number, "S" | "P")
            {
                let name = describe(&[tense, voice, mood]);
                let n = match m.verbs.iter().position(|(v, _)| *v == name) {
                    Some(n) => n,
                    None => {
                        m.verbs.push((name, Default::default()));
                        m.verbs.len() - 1
                    }
                };
                let cell = &mut m.verbs[n].1[row * 2 + usize::from(*number == "P")];
                if cell.is_empty() {
                    *cell = form.clone();
                }
            }
            if r.pos == "N"
                && let Some(row) = ["NOM", "GEN", "DAT", "ACC", "ABL", "VOC"]
                    .iter()
                    .position(|&c| c == info[0])
            {
                let cell = &mut table[row * 2 + usize::from(info[1] == "P")];
                if cell.is_empty() || r.freq == "A" {
                    *cell = form.clone()
                }
            }
            if r.freq == "A"
                && title.is_none()
                && matches!(
                    info,
                    ["NOM", "S", "M" | "C", ..]
                        | ["PRES", "ACTIVE", "IND", "1", "S"]
                        | ["NOM", "P", _, "CARD"]
                )
            {
                title = Some(form)
            }
        }
        if m.analyses.is_empty() {
            return None;
        }
        if e.pos == "N" && !table[0].is_empty() {
            title = Some(if table[2].is_empty() {
                table[0].clone()
            } else {
                format!("{}, {}", table[0], table[2])
            });
            m.forms = Some(table);
        }
        m.head = title.unwrap_or_else(|| query.to_string());
    }
    if m.head.is_empty() {
        m.head = e.stems[0].clone()
    }
    m.definition = e.meaning.clone();
    Some(m)
}

impl Lexicon {
    pub fn lookup(&self, text: &str) -> Vec<Match> {
        let query = key(text);
        if query.is_empty() || query.len() > 64 || !query.is_ascii() {
            return vec![];
        }
        let mut result = vec![];
        for row in self
            .uniques
            .lines()
            .collect::<Vec<_>>()
            .as_chunks::<3>()
            .0
            .iter()
            .filter(|r| r[0].eq_ignore_ascii_case(&query))
        {
            let tags: Vec<_> = row[1].split_whitespace().collect();
            if tags.len() > 8 {
                result.push(Match {
                    head: query.clone(),
                    kind: kind(tags[0]),
                    definition: row[2].into(),
                    analyses: vec![describe(&tags[3..tags.len() - 6])],
                    ..Default::default()
                });
            }
        }
        let mut ids = (0..=query.len().min(19))
            .filter_map(|i| self.index.get(&query[..i]))
            .flatten()
            .copied()
            .collect::<Vec<_>>();
        ids.sort_unstable_by_key(|&i| (&self.entries[i].freq, i));
        ids.dedup();
        for id in ids {
            if let Some(entry) = analyze(self, &self.entries[id], &query) {
                result.push(entry)
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn independent_forms() {
        let package =
            crate::packages::Package::load(std::path::Path::new("data/library/whitaker.losbook"))
                .unwrap();
        let lookup = |q: &str| package.lexicon.as_ref().unwrap().lookup(q);
        assert!(
            lookup("amat")
                .iter()
                .any(|m| m.verbs.iter().any(|(_, v)| v[4] == "amat"))
        );
        let r = lookup("partēs");
        let parts = r.iter().find(|m| m.head == "pars, partis").unwrap();
        let forms = parts.forms.as_ref().unwrap();
        assert_eq!(forms[7], "partes");
        assert_eq!(forms[1], "partes");
        assert_eq!(forms[11], "partes");
        assert!(
            lookup("Amīcōrum")
                .iter()
                .any(|m| m.head.starts_with("amicus"))
        );
        assert!(lookup("puellae").iter().any(|m| m.analyses.len() >= 4));
        let gallia = lookup("Gallia");
        let gaul = gallia.iter().find(|m| m.head == "Gallia, Galliae").unwrap();
        assert!(
            gaul.analyses
                .iter()
                .any(|a| a == "nominative singular feminine")
        );
        assert!(gaul.analyses.iter().all(|a| a.ends_with("feminine")));
        assert!(lookup("est").iter().any(|m| m.head == "sum"));
        assert!(lookup("Zzyxxyzzy").is_empty());
    }
}

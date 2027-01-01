// SPDX-License-Identifier: MPL-2.0
//! Generated from IANA and CLDR. The stored ID never depends on the UI locale.
use std::{collections::BTreeMap, sync::LazyLock};
struct Language {
    names: [String; 4],
    search: String,
}
static INDEX: LazyLock<BTreeMap<String, Language>> = LazyLock::new(|| {
    let data: BTreeMap<String, [String; 4]> =
        serde_json::from_str(include_str!("../data/languages.json")).unwrap();
    data.into_iter()
        .map(|(id, names)| {
            let search = names.join(" ").to_lowercase();
            (id, Language { names, search })
        })
        .collect()
});
pub fn known(id: &str) -> bool {
    INDEX.contains_key(id)
}
pub fn name(id: &str, locale: usize) -> &str {
    if locale == 2 {
        match id {
            "la" => return "Latīna",
            "grc" => return "Graeca antīqua",
            "en" => return "Anglica",
            "de" => return "Germānica",
            _ => {}
        }
    }
    INDEX
        .get(id)
        .map_or(id, |l| l.names[usize::from(locale == 1)].as_str())
}
pub fn label(id: &str, locale: usize) -> String {
    let n = name(id, locale);
    match INDEX.get(id).map(|l| l.names[2].as_str()) {
        Some(s) if !s.is_empty() && n != s => format!("{n} · {s}  ({id})"),
        _ => format!("{n}  ({id})"),
    }
}
pub fn matches(id: &str, q: &str) -> bool {
    let q = q.trim().to_lowercase();
    id.to_lowercase().starts_with(&q)
        || INDEX.get(id).is_some_and(|l| l.search.contains(&q))
        || name(id, 2).to_lowercase().contains(&q)
}
pub fn suggestions(input: &str) -> Vec<&'static str> {
    let q = input.trim().to_lowercase();
    if q.is_empty() {
        return vec![];
    }
    let mut rows = INDEX
        .iter()
        .filter_map(|(id, l)| {
            let rank = if id.eq_ignore_ascii_case(&q) {
                0
            } else if l.search.contains(&q) || name(id, 2).to_lowercase().contains(&q) {
                if l.names.iter().any(|n| n.to_lowercase() == q) || name(id, 2).to_lowercase() == q
                {
                    1
                } else if l.names.iter().any(|n| n.to_lowercase().starts_with(&q)) {
                    2
                } else {
                    4
                }
            } else if id.starts_with(&q) {
                3
            } else {
                return None;
            };
            Some((rank, &l.names[0], id.as_str()))
        })
        .collect::<Vec<_>>();
    rows.sort_unstable();
    rows.into_iter().take(5).map(|r| r.2).collect()
}
pub fn resolve(input: &str) -> Option<&'static str> {
    let q = input.trim().to_lowercase();
    let id = *suggestions(&q).first()?;
    (id.eq_ignore_ascii_case(&q)
        || name(id, 2).to_lowercase() == q
        || INDEX[id].names.iter().any(|n| n.to_lowercase() == q))
    .then_some(id)
}
#[test]
fn search_languages() {
    for (q, id) in [
        ("日本語", "ja"),
        ("Español", "es"),
        ("Latin", "la"),
        ("Altgriechisch", "grc"),
        ("zh-hant", "zh-Hant"),
        ("Sumerian", "sux"),
        ("Biblical Hebrew", "hbo"),
        ("Grabar", "xcl"),
    ] {
        assert_eq!(resolve(q), Some(id));
    }
    assert_eq!(resolve("jap"), None);
    assert_eq!(suggestions("jap")[0], "ja");
}

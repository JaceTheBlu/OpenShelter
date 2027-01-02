//! Localization checks (`docs/DATA_FORMAT.md` § 8).
//!
//! A key is required if a definition names it or if any language defines it. A required key
//! missing in English is an error; missing in another language, a warning.

use std::collections::{BTreeMap, BTreeSet};

use crate::data::convert::PackContent;
use crate::data::validate::outside;
use crate::error::{DataError, DataErrorKind, DataWarning, DataWarningKind};

/// Language that must define every key.
pub(crate) const REFERENCE_LANGUAGE: &str = "en";

/// Where a key is first required: file and field.
type Origin = (String, String);

/// Checks the texts of every pack.
pub(super) fn check(
    contents: &[PackContent],
    errors: &mut Vec<DataError>,
    warnings: &mut Vec<DataWarning>,
) {
    let texts = merge(contents, errors);
    let mut required = referenced_keys(contents);
    for (key, file) in texts.values().flatten() {
        required
            .entry(key.clone())
            .or_insert_with(|| (file.clone(), key.clone()));
    }
    let mut languages: BTreeSet<&str> = texts.keys().map(String::as_str).collect();
    languages.insert(REFERENCE_LANGUAGE);
    for (key, (file, field)) in &required {
        for &language in &languages {
            let is_defined = texts
                .get(language)
                .is_some_and(|keys| keys.contains_key(key));
            if is_defined {
                continue;
            }
            let (file, field, key) = (file.clone(), field.clone(), key.clone());
            if language == REFERENCE_LANGUAGE {
                let kind = DataErrorKind::MissingEnglishText { key };
                errors.push(DataError { file, field, kind });
            } else {
                let language = language.to_owned();
                let kind = DataWarningKind::MissingText { language, key };
                warnings.push(DataWarning { file, field, kind });
            }
        }
    }
}

/// Keys defined by every pack, by language, with the file that defines each.
///
/// A key defined twice in the same language is reported.
fn merge(
    contents: &[PackContent],
    errors: &mut Vec<DataError>,
) -> BTreeMap<String, BTreeMap<String, String>> {
    let mut texts: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for (language, file) in contents.iter().flat_map(|c| &c.localization) {
        let keys = texts.entry(language.clone()).or_default();
        for key in file.value.keys() {
            if keys.contains_key(key) {
                errors.push(DataError {
                    file: file.file.clone(),
                    field: key.clone(),
                    kind: DataErrorKind::DuplicateText {
                        language: language.clone(),
                        key: key.clone(),
                    },
                });
            } else {
                keys.insert(key.clone(), file.file.clone());
            }
        }
    }
    texts
}

/// The keys of the hair styles of a pack, each with its file and field.
fn hair_style_keys(content: &PackContent) -> Vec<(&str, String, &str)> {
    let Some(file) = &content.appearance else {
        return Vec::new();
    };
    let lists = [
        ("female", &file.value.female_styles),
        ("male", &file.value.male_styles),
    ];
    let keys = lists.into_iter().flat_map(|(sex, list)| {
        list.iter().enumerate().map(move |(index, style)| {
            let field = format!("hair_styles.{sex}[{index}].name_key");
            (file.file.as_str(), field, style.name_key.as_str())
        })
    });
    keys.collect()
}

/// Keys named by the definitions, with the first file and field that name each.
fn referenced_keys(contents: &[PackContent]) -> BTreeMap<String, Origin> {
    let mut keys = BTreeMap::new();
    let mut add = |key: &str, file: &str, field: &str| {
        keys.entry(key.to_owned())
            .or_insert_with(|| (file.to_owned(), field.to_owned()));
    };
    for content in contents {
        let pack = &content.pack;
        add(&pack.value.name_key, &pack.file, "name_key");
        add(&pack.value.description_key, &pack.file, "description_key");
        for (index, r) in content.resources.iter().enumerate() {
            add(
                &r.value.name_key,
                &r.file,
                &format!("resources[{index}].name_key"),
            );
        }
        for (index, g) in content.hud_groups.iter().enumerate() {
            add(
                &g.value.name_key,
                &g.file,
                &format!("hud_groups[{index}].name_key"),
            );
        }
        for (index, a) in content.aptitudes.iter().enumerate() {
            add(
                &a.value.name_key,
                &a.file,
                &format!("aptitudes[{index}].name_key"),
            );
            add(
                &a.value.short_key,
                &a.file,
                &format!("aptitudes[{index}].short_key"),
            );
        }
        for (file, field, key) in hair_style_keys(content) {
            add(key, file, &field);
        }
        if let Some(file) = &content.rarities {
            for (index, r) in file.value.rarities.iter().enumerate() {
                let field = format!("rarities[{index}].name_key");
                add(&r.name_key, &file.file, &field);
            }
        }
        for i in &content.items {
            add(&i.value.name_key, &i.file, "name_key");
            add(&i.value.description_key, &i.file, "description_key");
        }
        for t in &content.themes {
            add(&t.value.name_key, &t.file, "name_key");
        }
        for r in &content.rooms {
            add(&r.value.name_key, &r.file, "name_key");
            add(&r.value.description_key, &r.file, "description_key");
        }
        for i in &content.incidents {
            add(&i.value.name_key, &i.file, "name_key");
        }
        for e in &content.enemies {
            add(&e.value.name_key, &e.file, "name_key");
        }
        for l in &content.locations {
            add(&l.value.name_key, &l.file, "name_key");
        }
        for q in &content.quests {
            add(&q.value.name_key, &q.file, "name_key");
            add(&q.value.description_key, &q.file, "description_key");
            for dialogue in q.value.rooms.iter().filter_map(|r| r.dialogue.as_ref()) {
                add(&dialogue.text_key, &q.file, "rooms.dialogue.text_key");
                for option in &dialogue.options {
                    add(&option.text_key, &q.file, "rooms.dialogue.options.text_key");
                }
            }
        }
        for r in &content.residents {
            add(&r.value.description_key, &r.file, "description_key");
        }
        for r in &content.robots {
            add(&r.value.name_key, &r.file, "name_key");
        }
        for c in &content.crates {
            add(&c.value.name_key, &c.file, "name_key");
        }
        for o in &content.objectives {
            add(&o.value.text_key, &o.file, "text_key");
        }
        for s in &content.seasons {
            add(&s.value.name_key, &s.file, "name_key");
        }
        if let Some(file) = &content.modes {
            for mode in &file.value.modes {
                add(&mode.name_key, &file.file, "modes.name_key");
                add(&mode.description_key, &file.file, "modes.description_key");
            }
        }
        for (key, file) in outside::journal_keys(content) {
            add(key, file, key);
        }
    }
    keys
}

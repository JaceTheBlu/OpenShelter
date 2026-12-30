//! The packs of the repository are valid and meet the content requirements of the `base` pack
//! (`docs/DATA_FORMAT.md` § 4 and § 7).

use std::path::Path;

use openshelter_core::data::load_packs;

#[test]
fn repository_packs_load_without_error_or_warning() {
    let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    let loaded = load_packs(&packs).unwrap_or_else(|errors| panic!("{errors:#?}"));
    assert_eq!(loaded.warnings, Vec::new());
    let registry = loaded.registry;
    assert_eq!(registry.aptitudes().count(), 7);
    let names = registry.names();
    assert!(names.female.len() >= 50, "{}", names.female.len());
    assert!(names.male.len() >= 50, "{}", names.male.len());
    assert!(names.last.len() >= 100, "{}", names.last.len());
    assert_eq!(registry.languages().collect::<Vec<_>>(), ["en", "fr"]);
}

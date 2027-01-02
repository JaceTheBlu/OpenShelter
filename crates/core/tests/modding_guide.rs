//! The JSON blocks of `docs/MODDING.md` and `docs/MODDING.en.md` that are marked with a file of
//! an example pack hold the same data as that file.

use std::fs;
use std::path::Path;

use serde_json::Value;

const MARKER: &str = "<!-- examples/";

#[test]
fn the_tutorial_shows_the_files_of_the_example_mod() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut shown = Vec::new();
    for guide in ["docs/MODDING.md", "docs/MODDING.en.md"] {
        let text = fs::read_to_string(repository.join(guide)).unwrap();
        let mut files = Vec::new();
        for part in text.split(MARKER).skip(1) {
            let (path, rest) = part.split_once(" -->").unwrap();
            let block = rest.split("```").nth(1).unwrap();
            let block = block.strip_prefix("json").unwrap();
            let file = fs::read_to_string(repository.join("examples").join(path)).unwrap();
            let file: Value = serde_json::from_str(&file).unwrap();
            let block: Value = serde_json::from_str(block).unwrap();
            assert_eq!(block, file, "{guide}: {path}");
            files.push(path.to_owned());
        }
        shown.push(files);
    }
    assert_eq!(
        shown[0].len(),
        11,
        "every file of the brewery but its images"
    );
    assert_eq!(shown[0], shown[1], "the translation shows the same files");
}

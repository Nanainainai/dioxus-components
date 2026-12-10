use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    // If any TS files change, re-run the build script
    lazy_js_bundle::LazyTypeScriptBindings::new()
        .with_watching("./src/ts")
        .with_binding("./src/ts/focus-trap.ts", "./src/js/focus-trap.js")
        .run();

    validate_unique_shorthand_ids(Path::new("./src"));
}

fn validate_unique_shorthand_ids(root: &Path) {
    let mut seen: HashMap<String, PathBuf> = HashMap::new();
    let mut stack = vec![root.to_path_buf()];

    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                println!("cargo:rerun-if-changed={}", path.display());
                let Ok(content) = fs::read_to_string(&path) else {
                    continue;
                };
                for id in extract_shorthand_ids(&content) {
                    if let Some(prev) = seen.insert(id.clone(), path.clone()) {
                        panic!(
                            "Duplicate #[shorthand(\"{id}\")] declaration found in {} and {}",
                            prev.display(),
                            path.display()
                        );
                    }
                }
            }
        }
    }
}

fn extract_shorthand_ids(source: &str) -> Vec<String> {
    let mut ids = Vec::new();
    for line in source.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") {
            continue;
        }
        for prefix in [
            r#"#[shorthand(""#,
            r#"#[dioxus_primitives::shorthand(""#,
            r#"#[dioxus_attributes::shorthand(""#,
            r#"#[shorthand_component(""#,
        ] {
            if let Some(rest) = trimmed.strip_prefix(prefix) {
                if let Some((id, _)) = rest.split_once(r#"")]"#) {
                    ids.push(id.to_string());
                }
            }
        }
    }
    ids
}

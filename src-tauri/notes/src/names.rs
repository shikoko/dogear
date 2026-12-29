//! Names of folders and files: ones that Windows takes, and that never lead out of the folder they're in.

use std::path::{Component, Path};

/// Windows takes none of these in a name.
const FORBIDDEN: &str = r#"<>:"/\|?*"#;
/// Some letters are left for the folders above it.
#[cfg(not(target_family = "wasm"))]
const LONGEST: usize = 200;

/// Windows takes "con" and "com1.txt" for something else than a file.
fn is_reserved(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default().to_uppercase();
    let numbered =
        |word: &str| stem.strip_prefix(word).is_some_and(|n| n.len() == 1 && n != "0" && n.parse::<u8>().is_ok());
    ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str()) || numbered("COM") || numbered("LPT")
}

/// A name Windows takes for a folder.
pub fn folder_name(name: &str) -> String {
    let clean: String = name.chars().map(|c| if c.is_control() || FORBIDDEN.contains(c) { ' ' } else { c }).collect();
    let clean = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    let clean: String = clean.chars().take(60).collect();
    let clean = clean.trim_matches([' ', '.']).to_string();
    if clean.is_empty() || is_reserved(&clean) { format!("Project {clean}").trim().to_string() } else { clean }
}

/// The start of what you said, for the folder's name: "bench-blocks-the-door".
pub(crate) fn slug(text: &str) -> String {
    let words: String = text.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    let words = words.split_whitespace().take(6).collect::<Vec<_>>().join("-");
    words.chars().take(48).collect::<String>().trim_matches('-').to_string()
}

/// A name of a file or a folder, and not a way out of the one it's in.
pub fn is_plain(name: &str) -> bool {
    let mut parts = Path::new(name).components();
    matches!((parts.next(), parts.next()), (Some(Component::Normal(_)), None))
}

/// The same for a name that comes from another computer: it's also one that Windows takes as it is, and not one of
/// Dogear's own files, which start with a dot. The server looks at that too (cloud/src/versions.ts).
#[cfg(not(target_family = "wasm"))]
pub(crate) fn is_safe(name: &str) -> bool {
    let odd = |c: char| c.is_control() || FORBIDDEN.contains(c);
    is_plain(name)
        && !name.contains(odd)
        && !name.starts_with(['.', ' '])
        && !name.ends_with(['.', ' '])
        && !is_reserved(name)
        && name.chars().count() <= LONGEST
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_names_make_safe_folders() {
        assert_eq!(folder_name("Feast: of/the  Forgotten?"), "Feast of the Forgotten");
        assert_eq!(folder_name("con"), "Project con");
        assert_eq!(folder_name("COM1.x"), "Project COM1.x");
        assert_eq!(folder_name("Comfy"), "Comfy");
        assert_eq!(folder_name(" .. "), "Project");
    }

    #[test]
    fn a_name_from_another_computer_stays_where_its_put() {
        for safe in ["2026-12-24 020200 the-bench", "picture.png", "Lantern Town", "v1.2", "común"] {
            assert!(is_safe(safe), "{safe}");
        }
        let long = "a".repeat(201);
        for other in [
            "", "..", ".", "a/b", r"a\b", "C:", "a:b", ".lock", " a", "a ", "a.", "nul", "Com1.md", "a\nb", "a?", &long,
        ] {
            assert!(!is_safe(other), "{other}");
        }
    }
}

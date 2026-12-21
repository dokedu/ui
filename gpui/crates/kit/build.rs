//! Generates the `Icon` enum and the embedded asset table from `assets/`.
//!
//! The web and native kits share @dokedu/icons. Run mise run gpui:assets to sync.
use std::{collections::BTreeMap, env, fmt::Write as _, fs, path::Path};

fn pascal(name: &str) -> String {
    name.split(['-', '_'])
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect::<String>(),
                None => String::new(),
            }
        })
        .collect()
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let assets = root.join("assets");
    println!("cargo:rerun-if-changed=assets");

    let mut files: BTreeMap<String, String> =
        serde_json::from_slice(&fs::read(assets.join("icons.json")).unwrap()).unwrap();
    // Directional components control which glyphs callers can select.
    let mut internal = BTreeMap::new();
    for dir in ["up", "down", "left", "right"] {
        for name in [format!("chevron-{dir}"), format!("caret-{dir}-filled")] {
            internal.insert(name.clone(), files.remove(&name).unwrap());
        }
    }
    internal.insert("chevron-up-down".into(), files.remove("chevron-up-down").unwrap());
    for name in ["spinner", "textarea-grip", "resize-grip"] {
        internal.insert(name.into(), fs::read_to_string(assets.join(format!("internal/{name}.svg"))).unwrap());
    }
    let icons = files.keys().collect::<Vec<_>>();
    let mut out = String::new();

    writeln!(out, "/// Every icon in the kit. Generated from `assets/icons.json`.").unwrap();
    writeln!(out, "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]").unwrap();
    writeln!(out, "pub enum Icon {{").unwrap();
    for name in &icons {
        writeln!(out, "    {},", pascal(name)).unwrap();
    }
    writeln!(out, "}}\n").unwrap();
    writeln!(out, "impl Icon {{").unwrap();
    writeln!(
        out,
        "    pub const ALL: &[Icon] = &[{}];",
        icons.iter().map(|n| format!("Icon::{}", pascal(n))).collect::<Vec<_>>().join(", ")
    )
    .unwrap();
    writeln!(out, "    pub fn name(self) -> &'static str {{\n        match self {{").unwrap();
    for name in &icons {
        writeln!(out, "            Icon::{} => \"{name}\",", pascal(name)).unwrap();
    }
    writeln!(out, "        }}\n    }}\n").unwrap();
    writeln!(out, "    pub(crate) fn path(self) -> &'static str {{\n        match self {{").unwrap();
    for name in &icons {
        writeln!(out, "            Icon::{} => \"icons/{name}.svg\",", pascal(name)).unwrap();
    }
    writeln!(out, "        }}\n    }}\n}}\n").unwrap();

    writeln!(out, "pub(crate) static EMBEDDED: &[(&str, &[u8])] = &[").unwrap();
    let mut entries = BTreeMap::new();
    for font in [
        "inter-regular",
        "inter-medium",
        "inter-semibold",
        "inter-bold",
        "jetbrainsmono-regular",
        "jetbrainsmono-medium",
    ] {
        let path = format!("fonts/{font}.ttf");
        entries
            .insert(path.clone(), format!("include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/assets/{path}\"))"));
    }
    for (dir, group) in [("icons", files), ("internal", internal)] {
        for (name, svg) in group {
            entries.insert(format!("{dir}/{name}.svg"), format!("{svg:?}.as_bytes()"));
        }
    }
    // Sort complete paths, including extensions, for binary search.
    for (path, data) in entries {
        writeln!(out, "    ({path:?}, {data}),").unwrap();
    }
    writeln!(out, "];").unwrap();

    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("assets.rs"), out).unwrap();
}

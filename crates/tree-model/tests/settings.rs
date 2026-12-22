//! `docs/settings.md` is written from the table of properties, so it cannot fall behind.
//!
//! `UPDATE_DOCS=1 cargo test -p tree-model --test settings` writes it again.
use tree_model::Kind;
use tree_model::examples::EXAMPLES;
use tree_model::presets::PRESETS;
use tree_model::properties::{Holds, Property, properties};

fn row(p: &Property) -> String {
    let (default, values) = match p.holds {
        Holds::Number {
            default,
            range: (from, to),
            unit,
            ..
        } => (format!("{default}{unit}"), format!("{from} to {to}")),
        Holds::Choice(names) => (names[0].to_string(), names.join(", ")),
        Holds::Color(color) => (color.to_string(), "a colour".to_string()),
    };
    let marks = [
        p.varies.then_some("±"),
        p.across.then_some("P"),
        p.along.map(|_| "B"),
    ];
    let marks = marks.into_iter().flatten().collect::<Vec<_>>().join(" ");
    let only = p.only.map_or(String::new(), |(key, names)| {
        format!(" Only when `{key}` is {}.", names.join(" or "))
    });
    let (group, label, key, about) = (p.group, p.label, p.key, p.about);
    format!("| {group} | {label} | `{key}` | {default} | {values} | {marks} | {about}{only} |\n")
}

fn text() -> String {
    let mut out = String::from(
        "# Settings\n\nEvery setting of every kind of generator. A test writes this file from \
         `crates/tree-model/src/properties.rs`; change the text there.\n\n**±** can differ from \
         part to part by chance. **P** has a curve over the parent, from the first to the last \
         place on it. **B** has a curve from the base of a part to its tip.\n",
    );
    for kind in Kind::ALL {
        out += &format!("\n## {}\n\n", kind.name());
        let presets = PRESETS.iter().filter(|p| p.kind == kind);
        let presets: Vec<_> = presets.map(|p| p.name).collect();
        if !presets.is_empty() {
            out += &format!("In the library: {}.\n\n", presets.join(", "));
        }
        out += "| Section | Setting | In files | Default | Values | | What it does |\n";
        out += "|---|---|---|---|---|---|---|\n";
        out.extend(properties(kind).map(row));
    }
    out += "\n## Examples\n\n";
    out.extend(
        EXAMPLES
            .iter()
            .map(|e| format!("- **{}**: {}\n", e.name, e.about)),
    );
    out
}

#[test]
fn the_reference_is_up_to_date() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/settings.md");
    if std::env::var_os("UPDATE_DOCS").is_some() {
        std::fs::write(path, text()).unwrap();
    }
    // Git may give Windows other line ends.
    let written = std::fs::read_to_string(path).unwrap_or_default();
    assert!(
        written.replace("\r\n", "\n") == text(),
        "run UPDATE_DOCS=1 cargo test -p tree-model --test settings"
    );
}

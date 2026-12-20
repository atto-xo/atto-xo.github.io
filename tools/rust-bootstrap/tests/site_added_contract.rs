//! Added integration contract tests for the atto-xo.github.io bootstrap crate.
//! Exercises only the existing public API: `safe_relative_path` and the
//! `REPOSITORY` / `PHASE` constants. Offline; no filesystem access needed.
use atto_xo_github_io_rust_check::{safe_relative_path, PHASE, REPOSITORY};

#[test]
fn repository_metadata_is_stable() {
    assert_eq!(REPOSITORY, "atto-xo.github.io");
    assert_eq!(PHASE, "P2");
}

#[test]
fn site_relative_paths_are_admitted() {
    assert!(safe_relative_path("workflows/ci.yml"));
    assert!(safe_relative_path("index.html"));
    assert!(safe_relative_path("posts/2026/cycle-1.html"));
    assert!(safe_relative_path("assets/site.css"));
    // Dots inside a segment are ordinary characters.
    assert!(safe_relative_path("v1.2.3/release-notes.md"));
}

#[test]
fn site_paths_cannot_escape_the_root() {
    assert!(!safe_relative_path("")); // empty is not a link target
    assert!(!safe_relative_path("/var/tmp")); // absolute
    assert!(!safe_relative_path("../secrets.txt")); // parent escape
    assert!(!safe_relative_path(".."));
    assert!(!safe_relative_path("posts/../drafts/x.html")); // interior escape
    assert!(!safe_relative_path("./index.html")); // explicit current dir
    assert!(!safe_relative_path("posts//x.html")); // empty segment
    assert!(!safe_relative_path("posts/")); // trailing empty segment
    // Byte set is ASCII alphanumeric plus - _ . /
    assert!(!safe_relative_path("my page.html")); // space
    assert!(!safe_relative_path("café.html")); // non-ASCII
    assert!(!safe_relative_path("a?b=c")); // query characters
}

#[test]
fn prefix_closure_and_segment_invariants() {
    // Property check 1: every proper prefix of an accepted path is accepted
    // (cutting trailing segments keeps every remaining segment valid).
    let full = "posts/2026/cycle-1.html";
    assert!(safe_relative_path(full));
    let segments: Vec<&str> = full.split('/').collect();
    for k in 1..segments.len() {
        let prefix = segments[..k].join("/");
        assert!(safe_relative_path(&prefix), "prefix {prefix:?}");
    }
    // Property check 2: appending one more clean segment preserves acceptance.
    for extra in ["more.html", "x/y.md", "a-b_c.d"] {
        assert!(safe_relative_path(&format!("{full}/{extra}")));
    }
    // Property check 3: a single ".." anywhere in the path rejects it,
    // regardless of how many clean segments surround it.
    let base = vec!["a.md"; 3];
    for k in 0..=3usize {
        let mut parts = base.clone();
        parts.insert(k, "..");
        assert!(!safe_relative_path(&parts.join("/")), "escape at slot {k}");
    }
}

#[test]
fn atto_contract_sketch_is_present_and_well_formed() {
    let src = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../contracts/site_contract.atto"
    ))
    .unwrap();
    assert!(src.contains("define module"));
    assert!(src.contains("pub fnc"));
    assert!(src.contains("end"));
}
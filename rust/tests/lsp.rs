//! LSP refactoring tests
mod common;

use common::{load, type_text};
use solid_kata::lsp::*;

fn declares_fly(owner: &str) -> bool {
    load("lsp")
        .methods_of(owner)
        .iter()
        .any(|m| m.name() == "fly" && m.params().is_empty())
}

/// Sparrow.fly should keep the same behavior
#[test]
fn fly_should_keep_same_behavior_for_sparrow() {
    let sparrow = Sparrow;
    assert_eq!("flap", sparrow.fly());
}

/// Bird should no longer expose non-LSP method fly()
#[test]
fn after_refactor_bird_should_not_have_non_lsp_methods_anymore() {
    assert!(!declares_fly("Bird"));
}

/// Non-flying birds should not define a fly() method (no panic! hacks)
#[test]
fn non_flying_birds_should_not_define_fly_method() {
    assert!(!declares_fly("Ostrich"));
}

/// Flying capability is extracted behind a Flyable trait with a fly() method
#[test]
fn flying_capability_should_be_exposed_via_contract() {
    let sources = load("lsp");

    assert!(sources.find_trait("Flyable").is_some(), "expected a `trait Flyable`");

    let has_fly_method = sources.trait_methods("Flyable").iter().any(|m| {
        m.name() == "fly" && m.params().is_empty() && m.returns(|t| type_text(t) == "String")
    });
    assert!(has_fly_method, "expected `fn fly(&self) -> String` in Flyable");
}

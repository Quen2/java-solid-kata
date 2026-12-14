//! OCP refactoring tests
mod common;

use common::{is_f64, is_string, load};

/// Calculator should no longer expose non-OCP method compute_discount(&str, f64)
#[test]
fn after_refactor_calculator_should_not_have_non_ocp_methods_anymore() {
    let sources = load("ocp");

    let has_bad_method = sources
        .methods_of("DiscountCalculator")
        .iter()
        .any(|m| m.param_matches(&[is_f64]));

    assert!(!has_bad_method);
}

/// Responsibilities are extracted into dedicated types with an apply(f64) method
#[test]
fn responsibilities_should_be_extracted_to_dedicated_types() {
    let sources = load("ocp");

    let found_apply_method = sources
        .all_methods()
        .iter()
        .filter(|m| m.owner != "DiscountCalculator")
        .any(|m| m.param_matches(&[is_f64]));

    assert!(found_apply_method);
}

/// Calculator should not rely on string-based conditions in compute_discount
#[test]
fn after_refactor_calculator_should_not_have_hardcoded_conditions() {
    let sources = load("ocp");

    let has_string_based_method = sources
        .methods_of("DiscountCalculator")
        .iter()
        .any(|m| m.name() == "compute_discount" && m.params().into_iter().any(is_string));

    assert!(!has_string_based_method);
}

/// Discount strategies share a common contract (trait)
#[test]
fn discount_strategies_should_share_common_contract() {
    let sources = load("ocp");

    let has_common_contract = sources.traits().next().is_some();

    assert!(has_common_contract);
}

//! SRP refactoring tests
mod common;

use common::{is_invoice, is_string, load};
use solid_kata::srp::*;

/// Invoice.summary should keep the same behavior
#[test]
fn summary_should_keep_same_behavior() {
    let invoice = Invoice::new("Alice", 42.5);

    assert_eq!("Alice owes 42.5", invoice.summary());
}

/// Invoice should no longer contain non-SRP methods (save_to_file, send_email)
#[test]
fn after_refactor_invoice_should_not_have_non_srp_methods_anymore() {
    let sources = load("srp");
    let names: Vec<String> = sources.methods_of("Invoice").iter().map(|m| m.name()).collect();

    for forbidden in ["save_to_file", "send_email", "save", "send"] {
        assert!(!names.iter().any(|n| n == forbidden), "Invoice still has `{forbidden}`");
    }
}

/// Responsibilities are extracted into dedicated types with proper methods and signatures
#[test]
fn responsibilities_should_be_extracted_to_dedicated_types() {
    let expected_methods = ["save_to_file(invoice: &Invoice, path: &str)", "send(invoice: &Invoice, to: &str)"];

    let sources = load("srp");
    let other_methods: Vec<_> = sources
        .all_methods()
        .into_iter()
        .filter(|m| m.owner != "Invoice")
        .collect();

    for expected in expected_methods {
        let found = other_methods
            .iter()
            .any(|m| m.param_matches(&[is_invoice, is_string]));

        assert!(found, "expected a method like `{expected}` outside Invoice");
    }
}

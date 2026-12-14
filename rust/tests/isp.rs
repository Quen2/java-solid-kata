//! ISP refactoring tests
mod common;

use common::{is_string, load, type_text};
use solid_kata::isp::*;

/// Printer.print should keep the same behavior
#[test]
fn print_should_keep_same_behavior_for_printer() {
    let printer = OldPrinter;
    assert_eq!("printing: doc", printer.print("doc"));
}

/// Fat interface should no longer exist after refactor (no MultiFunctionDevice)
#[test]
fn after_refactor_fat_interface_should_not_exist_anymore() {
    let sources = load("isp");

    assert!(!sources.file_stems.iter().any(|f| f == "multi_function_device"));
    assert!(!sources.has_type_named("MultiFunctionDevice"));
}

/// Non-capable devices should not declare unrelated methods (no panic! hacks)
#[test]
fn non_capable_devices_should_not_declare_unrelated_methods() {
    let sources = load("isp");
    let declared: Vec<String> = sources.methods_of("OldPrinter").iter().map(|m| m.name()).collect();

    assert!(!declared.iter().any(|n| n == "scan"));
    assert!(!declared.iter().any(|n| n == "fax"));
}

/// Capabilities are exposed via segregated traits (Printable, Scannable, Faxable)
#[test]
fn capabilities_should_be_exposed_via_segregated_contracts() {
    let sources = load("isp");

    let has_method = |trait_name: &str, name: &str| {
        sources.trait_methods(trait_name).iter().any(|m| {
            m.name() == name
                && m.param_matches(&[is_string])
                && m.returns(|t| type_text(t) == "String")
        })
    };

    let print_trait = sources.traits().find(|t| has_method(&t.ident.to_string(), "print"));
    let scan_trait = sources.traits().find(|t| has_method(&t.ident.to_string(), "scan"));

    assert!(print_trait.is_some(), "expected a trait with `fn print(&self, content: &str) -> String`");
    assert!(scan_trait.is_some(), "expected a trait with `fn scan(&self, content: &str) -> String`");
}

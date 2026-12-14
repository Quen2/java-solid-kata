//! DIP refactoring tests
mod common;

use common::{is_string, load, type_text, Method};
use quote::ToTokens;
use solid_kata::dip::*;

/// EmailSender.send should keep the same behavior
#[test]
fn send_should_keep_same_behavior_for_email_sender() {
    let email_sender = EmailSender;
    assert_eq!("email: hello", email_sender.send("hello"));
}

/// A MessageSender trait exists with a send(&str) -> String method
#[test]
fn message_sender_contract_should_exist() {
    let sources = load("dip");

    assert!(sources.find_trait("MessageSender").is_some(), "expected a `trait MessageSender`");

    let has_send_method = sources.trait_methods("MessageSender").iter().any(|m| {
        m.name() == "send" && m.param_matches(&[is_string]) && m.returns(|t| type_text(t) == "String")
    });
    assert!(has_send_method, "expected `fn send(&self, message: &str) -> String` in MessageSender");
}

/// NotificationService depends on abstraction via constructor injection
#[test]
fn notification_service_should_use_constructor_injection() {
    let sources = load("dip");

    // Constructors = associated functions (no `self`) of an inherent impl returning Self.
    let mut constructors = Vec::new();
    for imp in sources.impls_for("NotificationService").into_iter().filter(|i| i.trait_.is_none()) {
        let impl_generics = format!(
            "{} {}",
            imp.generics.to_token_stream(),
            imp.generics.where_clause.to_token_stream()
        );
        let methods = imp.items.iter().filter_map(|item| match item {
            syn::ImplItem::Fn(f) => Some(Method { owner: "NotificationService".into(), sig: &f.sig }),
            _ => None,
        });
        for m in methods {
            let returns_self = m.returns(|t| {
                let t = type_text(t);
                t == "Self" || t.starts_with("NotificationService")
            });
            if !m.has_receiver() && returns_self {
                constructors.push((m.params().len(), m.full_text(&impl_generics)));
            }
        }
    }

    let has_ctor_with_abstraction = constructors
        .iter()
        .any(|(arity, text)| *arity == 1 && text.contains("MessageSender"));
    assert!(has_ctor_with_abstraction, "expected e.g. `fn new(sender: Box<dyn MessageSender>) -> Self`");

    let strukt = sources.find_struct("NotificationService").expect("NotificationService struct");
    let is_unit_struct = matches!(strukt.fields, syn::Fields::Unit);
    let derives_default = strukt
        .attrs
        .iter()
        .any(|a| a.path().is_ident("derive") && a.to_token_stream().to_string().contains("Default"));
    let impls_default = sources.impls_for("NotificationService").iter().any(|i| {
        i.trait_.as_ref().is_some_and(|(_, path, _)| path.segments.last().is_some_and(|s| s.ident == "Default"))
    });
    let has_no_arg_ctor = constructors.iter().any(|(arity, _)| *arity == 0);
    assert!(!(is_unit_struct || derives_default || impls_default || has_no_arg_ctor));

    let has_concrete_field = strukt.fields.iter().any(|f| {
        let t = type_text(&f.ty);
        t.contains("EmailSender") || t.contains("SmsSender")
    });
    assert!(!has_concrete_field);
}

/// High-level notify method delegates to injected abstraction (single string parameter)
#[test]
fn notification_service_should_expose_simple_notify_api() {
    let sources = load("dip");
    let methods = sources.methods_of("NotificationService");

    let has_simple_notify = methods.iter().any(|m| {
        m.has_receiver() && m.param_matches(&[is_string]) && m.returns(|t| type_text(t) == "String")
    });
    assert!(has_simple_notify);

    let has_channel_based_api = methods
        .iter()
        .any(|m| m.name().to_lowercase().contains("notify") && m.param_matches(&[is_string, is_string]));
    assert!(!has_channel_based_api);
}

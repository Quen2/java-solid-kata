//! Rust has no runtime reflection, so the structural checks of the kata parse the
//! exercise sources with `syn` and expose a small "reflection-like" model:
//! which traits, structs and `impl` blocks exist, and the signatures of their methods.
#![allow(dead_code)]

use quote::ToTokens;
use std::fs;
use std::path::{Path, PathBuf};
use syn::{FnArg, ImplItem, Item, ReturnType, Signature, TraitItem, Type};

/// All the items declared in the sources of one principle (`src/<principle>/**/*.rs`).
pub struct Sources {
    pub file_stems: Vec<String>,
    pub items: Vec<Item>,
}

pub fn load(principle: &str) -> Sources {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect_rs_files(&root.join(principle), &mut files);
    let single_file = root.join(format!("{principle}.rs"));
    if single_file.is_file() {
        files.push(single_file);
    }

    let mut items = Vec::new();
    let mut file_stems = Vec::new();
    for file in files {
        let code = fs::read_to_string(&file).expect("cannot read source file");
        let parsed = syn::parse_file(&code)
            .unwrap_or_else(|e| panic!("cannot parse {}: {e}", file.display()));
        flatten_items(parsed.items, &mut items);
        file_stems.push(file.file_stem().unwrap().to_string_lossy().into_owned());
    }
    Sources { file_stems, items }
}

/// A method signature, either declared in a trait or defined in an `impl` block.
pub struct Method<'a> {
    /// Name of the trait declaring it, or of the type the `impl` block is for.
    pub owner: String,
    pub sig: &'a Signature,
}

impl Method<'_> {
    pub fn name(&self) -> String {
        self.sig.ident.to_string()
    }

    pub fn has_receiver(&self) -> bool {
        self.sig.inputs.iter().any(|a| matches!(a, FnArg::Receiver(_)))
    }

    /// Parameter types, excluding `self`.
    pub fn params(&self) -> Vec<&Type> {
        self.sig
            .inputs
            .iter()
            .filter_map(|a| match a {
                FnArg::Typed(p) => Some(p.ty.as_ref()),
                FnArg::Receiver(_) => None,
            })
            .collect()
    }

    pub fn param_matches(&self, predicates: &[fn(&Type) -> bool]) -> bool {
        let params = self.params();
        params.len() == predicates.len() && params.iter().zip(predicates).all(|(t, p)| p(t))
    }

    pub fn returns(&self, predicate: fn(&Type) -> bool) -> bool {
        match &self.sig.output {
            ReturnType::Type(_, ty) => predicate(ty),
            ReturnType::Default => false,
        }
    }

    /// Signature plus surrounding generics, as text (used to look for trait bounds).
    pub fn full_text(&self, impl_generics: &str) -> String {
        format!("{impl_generics} {}", self.sig.to_token_stream())
    }
}

impl Sources {
    pub fn traits(&self) -> impl Iterator<Item = &syn::ItemTrait> {
        self.items.iter().filter_map(|i| match i {
            Item::Trait(t) => Some(t),
            _ => None,
        })
    }

    pub fn find_trait(&self, name: &str) -> Option<&syn::ItemTrait> {
        self.traits().find(|t| t.ident == name)
    }

    pub fn find_struct(&self, name: &str) -> Option<&syn::ItemStruct> {
        self.items.iter().find_map(|i| match i {
            Item::Struct(s) if s.ident == name => Some(s),
            _ => None,
        })
    }

    pub fn has_type_named(&self, name: &str) -> bool {
        self.items.iter().any(|i| match i {
            Item::Trait(t) => t.ident == name,
            Item::Struct(s) => s.ident == name,
            Item::Enum(e) => e.ident == name,
            Item::Type(t) => t.ident == name,
            _ => false,
        })
    }

    pub fn impls(&self) -> impl Iterator<Item = &syn::ItemImpl> {
        self.items.iter().filter_map(|i| match i {
            Item::Impl(i) => Some(i),
            _ => None,
        })
    }

    /// `impl X { .. }` and `impl Trait for X { .. }` blocks.
    pub fn impls_for(&self, type_name: &str) -> Vec<&syn::ItemImpl> {
        self.impls()
            .filter(|i| self_type_name(i).as_deref() == Some(type_name))
            .collect()
    }

    /// Methods declared by traits and defined in `impl` blocks.
    pub fn all_methods(&self) -> Vec<Method<'_>> {
        let mut methods: Vec<Method> = self
            .traits()
            .flat_map(|t| {
                t.items.iter().filter_map(move |item| match item {
                    TraitItem::Fn(f) => Some(Method { owner: t.ident.to_string(), sig: &f.sig }),
                    _ => None,
                })
            })
            .collect();
        methods.extend(self.impls().flat_map(|i| {
            let owner = self_type_name(i).unwrap_or_default();
            i.items.iter().filter_map(move |item| match item {
                ImplItem::Fn(f) => Some(Method { owner: owner.clone(), sig: &f.sig }),
                _ => None,
            })
        }));
        methods
    }

    /// Methods defined for type `name` (inherent impls, trait impls) or declared by trait `name`.
    pub fn methods_of(&self, name: &str) -> Vec<Method<'_>> {
        self.all_methods().into_iter().filter(|m| m.owner == name).collect()
    }

    /// Methods of trait `name`.
    pub fn trait_methods(&self, name: &str) -> Vec<Method<'_>> {
        self.find_trait(name)
            .map(|t| {
                t.items
                    .iter()
                    .filter_map(|item| match item {
                        TraitItem::Fn(f) => Some(Method { owner: name.to_string(), sig: &f.sig }),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
}

pub fn self_type_name(i: &syn::ItemImpl) -> Option<String> {
    match i.self_ty.as_ref() {
        Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
        _ => None,
    }
}

/// Token text of a type without whitespace or lifetimes, e.g. `&'a str` -> `&str`.
pub fn type_text(ty: &Type) -> String {
    let text: String = ty.to_token_stream().to_string().split_whitespace().collect();
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\'' {
            while chars.peek().is_some_and(|c| c.is_alphanumeric() || *c == '_') {
                chars.next();
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// `&str`, `String`, `&String`, `impl AsRef<str>`, `impl Into<String>`.
pub fn is_string(ty: &Type) -> bool {
    matches!(
        type_text(ty).as_str(),
        "&str" | "String" | "&String" | "implAsRef<str>" | "implInto<String>"
    )
}

pub fn is_f64(ty: &Type) -> bool {
    type_text(ty) == "f64"
}

/// `Invoice` or `&Invoice` / `&mut Invoice`.
pub fn is_invoice(ty: &Type) -> bool {
    matches!(type_text(ty).as_str(), "Invoice" | "&Invoice" | "&mutInvoice")
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Inline `mod x { .. }` blocks are flattened so their items are inspected too.
fn flatten_items(items: Vec<Item>, out: &mut Vec<Item>) {
    for item in items {
        match item {
            Item::Mod(m) => {
                if let Some((_, inner)) = m.content {
                    flatten_items(inner, out);
                }
            }
            other => out.push(other),
        }
    }
}

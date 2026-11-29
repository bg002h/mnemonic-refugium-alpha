// Prints the top-level items of one Rust file, one per line:
// kind \t name \t start line \t end line \t T if cfg(test) \t the identifiers it names
// (code tokens, `{ident}` in format strings, and the last segment of each
// [`path`] doc link). A start line is extended over the `//` comments just
// above the item. `--fields <file> <Struct>` prints a struct's fields.
use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use syn::spanned::Spanned;
fn idents(ts: TokenStream, out: &mut std::collections::BTreeSet<String>) {
    for t in ts { match t { TokenTree::Ident(i) => { out.insert(i.to_string()); }, TokenTree::Group(g) => idents(g.stream(), out), TokenTree::Literal(l) => { let t = l.to_string(); for piece in t.split("[`").skip(1) { if let Some(end) = piece.find("`]") { let path = &piece[..end]; let last = path.rsplit("::").next().unwrap_or(path); let last = last.trim_end_matches("()"); if !last.is_empty() && last.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') { out.insert(last.to_string()); } } } let b = t.as_bytes(); let mut i = 0; while i < b.len() { if b[i] == b'{' { let mut j = i + 1; while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == b'_') { j += 1; } if j > i + 1 && j < b.len() && (b[j] == b'}' || b[j] == b':') && !b[i+1].is_ascii_digit() { out.insert(t[i+1..j].to_string()); } i = j; } else { i += 1; } } }, _ => {} } }
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--fields") { fields(&std::env::args().nth(2).unwrap(), &std::env::args().nth(3).unwrap()); return; }
    let path = std::env::args().nth(1).unwrap();
    let src = std::fs::read_to_string(&path).unwrap();
    let f = syn::parse_file(&src).unwrap();
    let lines: Vec<&str> = src.lines().collect();
    for it in &f.items {
        let (kind, name) = match it {
            syn::Item::Fn(x) => ("fn", x.sig.ident.to_string()),
            syn::Item::Struct(x) => ("struct", x.ident.to_string()),
            syn::Item::Enum(x) => ("enum", x.ident.to_string()),
            syn::Item::Const(x) => ("const", x.ident.to_string()),
            syn::Item::Static(x) => ("static", x.ident.to_string()),
            syn::Item::Type(x) => ("type", x.ident.to_string()),
            syn::Item::Mod(x) => ("mod", x.ident.to_string()),
            syn::Item::Use(_) => ("use", String::from("-")),
            syn::Item::Impl(x) => {
                let ty = x.self_ty.to_token_stream().to_string().replace(' ', "");
                let tr = x.trait_.as_ref().map(|t| t.1.to_token_stream().to_string().replace(' ', "")).unwrap_or_default();
                ("impl", if tr.is_empty() { ty } else { format!("{tr}for{ty}") })
            }
            syn::Item::Macro(x) => ("macro", x.mac.path.to_token_stream().to_string()),
            syn::Item::Trait(x) => ("trait", x.ident.to_string()),
            _ => ("other", String::from("?")),
        };
        let sp = it.span();
        let mut start = sp.start().line;
        let end = sp.end().line;
        // extend over contiguous preceding `//` comment lines (not `///`, already attrs)
        while start > 1 { let l = lines[start - 2].trim_start(); if l.starts_with("//") && !l.starts_with("///") && !l.starts_with("//!") { start -= 1 } else { break } }
        let mut ids = std::collections::BTreeSet::new();
        idents(it.to_token_stream(), &mut ids);
        let cfgtest = match it { syn::Item::Mod(m) => m.attrs.iter().any(|a| a.to_token_stream().to_string().contains("cfg (test)")), syn::Item::Fn(m) => m.attrs.iter().any(|a| a.to_token_stream().to_string().contains("cfg (test)")), _ => false };
        println!("{kind}\t{name}\t{start}\t{end}\t{}\t{}", if cfgtest {"T"} else {"-"}, ids.into_iter().collect::<Vec<_>>().join(","));
    }
}
#[allow(dead_code)]
pub fn fields(path: &str, name: &str) {
    let src = std::fs::read_to_string(path).unwrap();
    let f = syn::parse_file(&src).unwrap();
    for it in &f.items {
        if let syn::Item::Struct(s) = it {
            if s.ident != name { continue; }
            let derives: Vec<String> = s.attrs.iter().filter(|a| a.path().is_ident("derive")).map(|a| a.to_token_stream().to_string()).collect();
            println!("#derives\t{}", derives.join(" | "));
            for fl in &s.fields {
                let n = fl.ident.as_ref().unwrap().to_string();
                let ty = fl.ty.to_token_stream().to_string();
                let docs: Vec<String> = fl.attrs.iter().filter_map(|a| if a.path().is_ident("doc") { if let syn::Meta::NameValue(nv) = &a.meta { if let syn::Expr::Lit(l) = &nv.value { if let syn::Lit::Str(s) = &l.lit { return Some(s.value()); } } } None } else { None }).collect();
                let other: Vec<String> = fl.attrs.iter().filter(|a| !a.path().is_ident("doc")).map(|a| a.to_token_stream().to_string()).collect();
                println!("{}\t{}\t{}\t{}", n, ty, docs.join("\\n"), other.join(" "));
            }
        }
    }
}

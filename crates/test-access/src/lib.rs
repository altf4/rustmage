//! Opt-in visibility for the existing white-box fixtures. The engine does not
//! depend on this crate in production builds; no source files are rewritten.
use proc_macro::{Delimiter, Group, TokenStream, TokenTree};
use quote::{ToTokens, quote};
use syn::{Fields, ImplItem, Item, Visibility, parse_macro_input};

/// Applied only through `cfg_attr(feature = "test-support", ...)` in the engine.
/// Preserve trait implementations and function bodies, including local items.
#[proc_macro_attribute]
pub fn fixture(_attr: TokenStream, input: TokenStream) -> TokenStream {
    if let Some(output) = expose_functions(input.clone()) {
        return output;
    }
    let mut item = parse_macro_input!(input as Item);
    expose(&mut item);
    item.into_token_stream().into()
}

// syn buffers nested groups even when parsing just the signature. Keep the
// original body out of that buffer, especially for the large Game impls.
fn with_empty_body(head: &[TokenTree]) -> TokenStream {
    head.iter()
        .cloned()
        .chain([Group::new(Delimiter::Brace, TokenStream::new()).into()])
        .collect()
}

fn expose_functions(input: TokenStream) -> Option<TokenStream> {
    let mut head: Vec<_> = input.into_iter().collect();
    let TokenTree::Group(body) = head.pop()? else {
        return None;
    };
    if body.delimiter() != Delimiter::Brace {
        return None;
    }
    match syn::parse::<Item>(with_empty_body(&head)).ok()? {
        Item::Fn(function) => {
            let (attrs, defaultness, sig) =
                (function.attrs, function.modifiers.defaultness, function.sig);
            let mut output: TokenStream = quote!(#(#attrs)* pub #defaultness #sig).into();
            output.extend([TokenTree::Group(body)]);
            Some(output)
        }
        Item::Impl(item) => {
            head.push(TokenTree::Group(if item.trait_.is_some() {
                body
            } else {
                expose_methods(body)?
            }));
            Some(head.into_iter().collect())
        }
        _ => None,
    }
}

// Fast path for method-only impls. Associated items, inner attributes and
// ambiguous braces (e.g. const generics) use the ordinary parser instead.
fn expose_methods(body: Group) -> Option<Group> {
    let mut output = TokenStream::new();
    let mut head = Vec::new();
    for token in body.stream() {
        if let TokenTree::Group(group) = &token
            && group.delimiter() == Delimiter::Brace
        {
            let method = syn::parse::<syn::ImplItemFn>(with_empty_body(&head)).ok()?;
            let (attrs, defaultness, sig) =
                (method.attrs, method.modifiers.defaultness, method.sig);
            let header: TokenStream = quote!(#(#attrs)* pub #defaultness #sig).into();
            output.extend(header);
            output.extend([token]);
            head.clear();
        } else {
            head.push(token);
        }
    }
    if !head.is_empty() {
        return None;
    }
    let mut methods = Group::new(Delimiter::Brace, output);
    methods.set_span(body.span());
    Some(methods)
}

fn fields(fields: &mut Fields) {
    for field in fields.iter_mut() {
        field.vis = Visibility::Public(Default::default());
    }
}

fn expose(item: &mut Item) {
    let public = Visibility::Public(Default::default());
    match item {
        Item::Struct(item) => {
            item.vis = public;
            fields(&mut item.fields);
        }
        Item::Union(item) => {
            item.vis = public;
            for field in &mut item.fields.named {
                field.vis = Visibility::Public(Default::default());
            }
        }
        Item::Enum(item) => item.vis = public,
        Item::Type(item) => item.vis = public,
        Item::Trait(item) => item.vis = public,
        Item::Fn(item) => item.vis = public,
        Item::Static(item) => item.vis = public,
        Item::Const(item) if item.ident != "_" => item.vis = public,
        Item::Use(item) if !matches!(item.vis, Visibility::Inherited) => item.vis = public,
        Item::Mod(item) => {
            item.vis = public;
            if let Some((_, content)) = &mut item.content {
                for child in content {
                    expose(child);
                }
            }
        }
        Item::Impl(item) if item.trait_.is_none() => {
            for child in &mut item.items {
                match child {
                    ImplItem::Fn(item) => item.vis = Visibility::Public(Default::default()),
                    ImplItem::Const(item) if item.ident != "_" => {
                        item.vis = Visibility::Public(Default::default())
                    }
                    ImplItem::Type(item) => item.vis = Visibility::Public(Default::default()),
                    _ => {}
                }
            }
        }
        Item::Macro(item)
            if item
                .mac
                .path
                .segments
                .last()
                .is_some_and(|s| s.ident == "thread_local") =>
        {
            let mut declarations: syn::File = syn::parse2(item.mac.tokens.clone())
                .expect("thread_local fixture declarations are Rust static items");
            for item in &mut declarations.items {
                expose(item);
            }
            item.mac.tokens = declarations.into_token_stream();
        }
        _ => {}
    }
}

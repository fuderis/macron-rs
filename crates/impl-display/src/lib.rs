#![doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md"))]

use heck::{
    ToKebabCase, ToLowerCamelCase, ToPascalCase, ToShoutyKebabCase, ToShoutySnakeCase, ToSnakeCase,
    ToUpperCamelCase,
};
use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{
    parse::{Parse, ParseStream},
    parse_macro_input,
    token::Comma,
    Attribute, Data, DeriveInput, Expr, Fields, Ident, Meta, Token,
};

struct LetBinding {
    ident: Ident,
    expr: Expr,
}

#[derive(Default)]
struct DisplayAttr {
    fmt: Option<String>,
    rename_all: Option<String>,
    lets: Vec<LetBinding>,
    args: Vec<Expr>,
}

enum Item {
    Named(Ident, Expr),
    Positional(Expr),
}

struct DisplayArgs(Vec<Item>);

impl Parse for DisplayArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut items = Vec::new();
        while !input.is_empty() {
            // `ident = expr` (but not `ident == expr`: this is the `==` token, not `=`)
            if input.peek(Ident) && input.peek2(Token![=]) {
                let ident: Ident = input.parse()?;
                input.parse::<Token![=]>()?;
                let expr: Expr = input.parse()?;
                items.push(Item::Named(ident, expr));
            } else {
                items.push(Item::Positional(input.parse()?));
            }
            if input.is_empty() {
                break;
            }
            input.parse::<Comma>()?;
        }
        Ok(DisplayArgs(items))
    }
}

fn expect_str(expr: &Expr, msg: &str) -> syn::Result<String> {
    if let Expr::Lit(syn::ExprLit {
        lit: syn::Lit::Str(s),
        ..
    }) = expr
    {
        Ok(s.value())
    } else {
        Err(syn::Error::new_spanned(expr, msg))
    }
}

fn apply_rename(text: &str, style: Option<&str>) -> String {
    let Some(style) = style else {
        return text.to_string();
    };

    match style {
        "lowercase" => text.to_lowercase(),
        "uppercase" | "UPPERCASE" => text.to_uppercase(),
        "camelcase" | "camelCase" => text.to_lower_camel_case(),
        "CamelCase" => text.to_upper_camel_case(),
        "pascalcase" | "PascalCase" => text.to_pascal_case(),
        "snakecase" | "snake_case" => text.to_snake_case(),
        "SNAKE_CASE" | "SCREAMING_SNAKE_CASE" => text.to_shouty_snake_case(),
        "kebabcase" | "kebab-case" => text.to_kebab_case(),
        "KEBAB-CASE" | "SCREAMING-KEBAB-CASE" => text.to_shouty_kebab_case(),
        _ => panic!("Unexpected text style '{style}'. Available variants: lowercase, uppercase, UPPERCASE, camelcase, CamelCase, pascalcase, PascalCase, snakecase, snake_case, SNAKE_CASE, SCREAMING_SNAKE_CASE, kebabcase, kebab-case, KEBAB-CASE, SCREAMING-KEBAB-CASE"),
    }
}

/// `{0}` -> `{_0}`, `{1:?}` -> `{_1:?}`, `{:>1$}` -> `{:>_1$}`.
/// Empty `{}`:
///   * there are additional expressions in the attribute -> remains a regular positional one (as in format!)
///   * there are no expressions, but the fields are tuple-based -> the n-th `{}` is converted to `{_n}` (old behavior)
/// `{{`, `}}`, `{name}`, `{_0}` are not touched.
fn normalize_format(fmt: &str, has_extra_args: bool, tuple_len: usize) -> String {
    let mut out = String::with_capacity(fmt.len() + 8);
    let mut chars = fmt.chars().peekable();
    let mut implicit = 0usize;

    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                out.push_str("{{");
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                out.push_str("}}");
            }
            '{' => {
                let mut inner = String::new();
                for ch in chars.by_ref() {
                    if ch == '}' {
                        break;
                    }
                    inner.push(ch);
                }

                let (arg, spec) = match inner.split_once(':') {
                    Some((a, s)) => (a.trim(), Some(s)),
                    None => (inner.trim(), None),
                };

                let arg = if arg.is_empty() {
                    let i = implicit;
                    implicit += 1;
                    if !has_extra_args && i < tuple_len {
                        format!("_{i}")
                    } else {
                        String::new()
                    }
                } else if arg.chars().all(|c| c.is_ascii_digit()) {
                    format!("_{arg}")
                } else {
                    arg.to_string()
                };

                out.push('{');
                out.push_str(&arg);
                if let Some(spec) = spec {
                    out.push(':');
                    out.push_str(&rewrite_spec(spec));
                }
                out.push('}');
            }
            _ => out.push(c),
        }
    }
    out
}

/// Inside the specification: `1$` -> `_1$` (width/precision from the field).
fn rewrite_spec(spec: &str) -> String {
    let chars: Vec<char> = spec.chars().collect();
    let mut out = String::with_capacity(spec.len() + 2);
    let mut i = 0;
    while i < chars.len() {
        let prev_ident = i > 0 && (chars[i - 1].is_alphanumeric() || chars[i - 1] == '_');
        if chars[i].is_ascii_digit() && !prev_ident {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            if i < chars.len() && chars[i] == '$' {
                out.push('_');
            }
            out.extend(&chars[start..i]);
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

fn parse_display_attrs(attrs: &[Attribute]) -> syn::Result<DisplayAttr> {
    let mut result = DisplayAttr::default();

    for attr in attrs {
        if !attr.path().is_ident("display") {
            continue;
        }

        match &attr.meta {
            Meta::NameValue(nv) => {
                result.fmt = Some(expect_str(
                    &nv.value,
                    "expected string literal in #[display = \"...\"]",
                )?);
            }

            Meta::List(_) => {
                let DisplayArgs(items) = attr.parse_args()?;
                for (i, item) in items.into_iter().enumerate() {
                    match item {
                        Item::Named(ident, expr) => {
                            if ident == "fmt" {
                                result.fmt =
                                    Some(expect_str(&expr, "`fmt` must be a string literal")?);
                            } else if ident == "rename_all" {
                                result.rename_all = Some(expect_str(
                                    &expr,
                                    "`rename_all` must be a string literal",
                                )?);
                            } else {
                                result.lets.push(LetBinding { ident, expr });
                            }
                        }
                        Item::Positional(expr) => {
                            // #[display("format {}", expr)] — первый литерал = fmt
                            if i == 0 && result.fmt.is_none() {
                                if let Ok(s) = expect_str(&expr, "") {
                                    result.fmt = Some(s);
                                    continue;
                                }
                            }
                            result.args.push(expr);
                        }
                    }
                }
            }

            Meta::Path(path) => {
                return Err(syn::Error::new_spanned(
                    path,
                    "unexpected bare #[display] attribute",
                ));
            }
        }
    }

    Ok(result)
}

fn emit_let_bindings(bindings: &[LetBinding]) -> proc_macro2::TokenStream {
    let stmts = bindings.iter().map(|b| {
        let ident = &b.ident;
        let expr = &b.expr;
        quote! { let #ident = #expr; }
    });
    quote! { #(#stmts)* }
}

/// General block: field bindings + let bindings + write! with arbitrary expressions.
fn emit_write(
    fmt: &str,
    lets: &[LetBinding],
    args: &[Expr],
    prelude: proc_macro2::TokenStream,
    tuple_len: usize,
) -> proc_macro2::TokenStream {
    let fmt = normalize_format(fmt, !args.is_empty(), tuple_len);
    let lets = emit_let_bindings(lets);
    quote! {
        {
            #prelude
            #lets
            write!(f, #fmt #(, #args)*)
        }
    }
}

#[proc_macro_derive(Display, attributes(display))]
pub fn impl_display(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let container_attr = match parse_display_attrs(&input.attrs) {
        Ok(val) => val,
        Err(err) => return err.to_compile_error().into(),
    };

    let ident = &input.ident;
    let container_rename_all = container_attr.rename_all.clone();

    let body = match &input.data {
        Data::Struct(st) => {
            if let Some(fmt) = &container_attr.fmt {
                // именованные поля -> `let name = &self.name;`
                // кортежные поля   -> `let _0 = &self.0;`
                let field_bindings: Vec<_> = match &st.fields {
                    Fields::Named(fields) => fields
                        .named
                        .iter()
                        .filter_map(|f| f.ident.as_ref())
                        .map(|id| quote! { let #id = &self.#id; })
                        .collect(),
                    Fields::Unnamed(fields) => (0..fields.unnamed.len())
                        .map(|i| {
                            let idx = syn::Index::from(i);
                            let name = format_ident!("_{}", i);
                            quote! { let #name = &self.#idx; }
                        })
                        .collect(),
                    Fields::Unit => Vec::new(),
                };

                let tuple_len = match &st.fields {
                    Fields::Unnamed(f) => f.unnamed.len(),
                    _ => 0,
                };

                emit_write(
                    fmt,
                    &container_attr.lets,
                    &container_attr.args,
                    quote! { #(#field_bindings)* },
                    tuple_len,
                )
            } else if let Fields::Unnamed(fields) = &st.fields {
                if fields.unnamed.len() == 1 {
                    quote! { write!(f, "{}", &self.0) }
                } else {
                    let name = apply_rename(&ident.to_string(), container_rename_all.as_deref());
                    quote! { write!(f, #name) }
                }
            } else {
                let name = apply_rename(&ident.to_string(), container_rename_all.as_deref());
                quote! { write!(f, #name) }
            }
        }

        Data::Enum(en) => {
            let mut matches = Vec::new();

            for variant in &en.variants {
                let var_attr = match parse_display_attrs(&variant.attrs) {
                    Ok(val) => val,
                    Err(err) => return err.to_compile_error().into(),
                };

                let var_ident = &variant.ident;
                let var_rename_all = var_attr
                    .rename_all
                    .clone()
                    .or_else(|| container_rename_all.clone());

                let match_arm = match &variant.fields {
                    Fields::Unit => {
                        if let Some(fmt) = &var_attr.fmt {
                            let block =
                                emit_write(fmt, &var_attr.lets, &var_attr.args, quote! {}, 0);
                            quote! { Self::#var_ident => #block }
                        } else {
                            let name =
                                apply_rename(&var_ident.to_string(), var_rename_all.as_deref());
                            quote! { Self::#var_ident => write!(f, #name) }
                        }
                    }

                    Fields::Named(fields) => {
                        let names = fields
                            .named
                            .iter()
                            .filter_map(|f| f.ident.as_ref())
                            .collect::<Vec<_>>();
                        if let Some(fmt) = &var_attr.fmt {
                            let block =
                                emit_write(fmt, &var_attr.lets, &var_attr.args, quote! {}, 0);
                            quote! { Self::#var_ident { #(#names,)* .. } => #block }
                        } else {
                            let name =
                                apply_rename(&var_ident.to_string(), var_rename_all.as_deref());
                            quote! { Self::#var_ident { .. } => write!(f, #name) }
                        }
                    }

                    Fields::Unnamed(fields) => {
                        if let Some(fmt) = &var_attr.fmt {
                            let names = (0..fields.unnamed.len())
                                .map(|i| format_ident!("_{}", i))
                                .collect::<Vec<_>>();
                            let block = emit_write(
                                fmt,
                                &var_attr.lets,
                                &var_attr.args,
                                quote! {},
                                fields.unnamed.len(),
                            );
                            quote! { Self::#var_ident(#(#names,)*) => #block }
                        } else if fields.unnamed.len() == 1 {
                            quote! { Self::#var_ident(ref arg) => write!(f, "{}", arg) }
                        } else {
                            let name =
                                apply_rename(&var_ident.to_string(), var_rename_all.as_deref());
                            quote! { Self::#var_ident(..) => write!(f, #name) }
                        }
                    }
                };
                matches.push(match_arm);
            }

            if matches.is_empty() {
                quote! { write!(f, "") }
            } else {
                quote! {
                    match self {
                        #(#matches,)*
                    }
                }
            }
        }
        _ => panic!("Only structs and enums are supported."),
    };

    quote! {
        impl ::std::fmt::Display for #ident {
            #[allow(unused_variables)]
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                #body
            }
        }
    }
    .into()
}

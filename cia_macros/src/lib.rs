/*
    cia_macros -- proc macros providing the `:=` / `~` sugar (`cai!` / `#[cia]`).
    Copyright (C) 2021 - 2026  Neutron3529

    This program is free software: you can redistribute it and/or modify
    it under the terms of the GNU General Public License as published by
    the Free Software Foundation, either version 3 of the License, or
    (at your option) any later version.

    This program is distributed in the hope that it will be useful,
    but WITHOUT ANY WARRANTY; without even the implied warranty of
    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
    GNU General Public License for more details.

    You should have received a copy of the GNU General Public License
    along with this program.  If not, see <https://www.gnu.org/licenses/>.
*/
//! `cia_macros` -- the proc macros behind the `:=` / `~` sugar.
//!
//! This crate exports two macros that share one transformation engine:
//!
//! - [`cai`] -- a function-like macro, `cai! { ... }`.
//! - [`cia`] -- an attribute macro, `#[cia] fn foo() { ... }`.
//!
//! Both rewrite the same two sugar forms inside the token stream they receive:
//!
//! - `lhs := rhs` and `let x: T := v` become
//!   `lhs = ::cia::CustomInitialize::custom_initialize(rhs)` (the `:=` turns
//!   into `=`, the rhs is wrapped, a `let` type annotation is kept as-is).
//! - `lhs ~ rhs` becomes `lhs.custom_assign(rhs)`.
//!
//! When `~` sugar is found, the expansion is prefixed with
//! `use ::cia::CustomAssign as _;` so the method resolves without a manual
//! import. Anonymous (`as _`) imports may repeat in one scope, so several
//! expansions never collide. `:=` is fully path-qualified and needs no import.
//! Both forms need the `cia` trait crate to be a direct dependency of the
//! calling crate (the expansion references `::cia::...`).
//!
//! # Why two macros, and what `#[cia]` can (not) do today
//!
//! `cai!` and `#[cia]` run the *same* [`rewrite`] engine, so `#[cia] fn foo()
//! {}` and `cai! { fn foo() {} }` are interchangeable in shape. The difference
//! is what rustc hands each macro:
//!
//! - A function-like macro's arguments are an **opaque token tree** -- rustc
//!   never parses them. So `cai! { fn foo() { x := 1; } }` carries sugar at
//!   any nesting depth, at statement *or* item level, and it all works today.
//! - An attribute macro's item is **parsed before expansion**. `x := 1` is not
//!   valid Rust, so `#[cia] fn foo() { x := 1; }` is a parse error before the
//!   macro ever runs. `#[cia]` therefore cannot carry sugar today; it is a
//!   reserved slot sharing the same engine, ready to light up if rustc ever
//!   lets attribute macros receive unparsed items.
//!
//! # Recursion
//!
//! The engine walks the stream as statements and recurses into *every*
//! brace/paren group, so sugar works at any depth: loop bodies, `break { ... }`
//! values, `if` / `else` arms, match arms, closures, and shapes like
//! `if loop { ... } { ... } else { ... }` that the old `macro_rules!` `cai!`
//! rejected. No fragment matchers (`expr` / `stmt`) are used, so nested
//! `:=` / `~` never trip rustc's parse-ahead rules.
//!
//! # Examples
//!
//! Function-like sugar (statement level and item level):
//! ```
//! use cia_macros::cai;
//!
//! cai! {
//!     fn obfuscated() -> i32 {
//!         let mut a: i32 := 0;   // -> ::cia::CustomInitialize::custom_initialize(0)
//!         a ~ 2;                 // -> a.custom_assign(2)
//!         let res = loop {       // nesting works: sugar inside the break block
//!             break {
//!                 let b: i32 := 7;
//!                 b
//!             }
//!         };
//!         a + res
//!     }
//! }
//!
//! fn main() {
//!     assert_eq!(obfuscated(), 9);
//! }
//! ```
//!
//! The attribute form shares the engine but cannot carry sugar yet (see above);
//! on valid Rust it is a pass-through:
//! ```
//! use cia_macros::cia;
//!
//! #[cia]
//! fn tagged() {
//!     let x = 1; // valid Rust -- passes through unchanged
//!     let _ = x;
//! }
//!
//! fn main() {
//!     tagged();
//! }
//! ```

use proc_macro::{Delimiter, Group, Ident, Punct, Spacing, Span, TokenStream, TokenTree};

/// Function-like sugar macro: `cai! { ... }`.
///
/// Rewrites `:=` / `~` sugar in its (opaque, unparsed) argument stream. See the
/// [crate-level docs](self).
#[proc_macro]
pub fn cai(item: TokenStream) -> TokenStream {
    rewrite(item)
}

/// Attribute sugar macro: `#[cia] fn foo() { ... }`.
///
/// Shares the exact transformation engine with [`cai`], so the two are
/// interchangeable in shape. Note rustc parses the attributed item before
/// expansion, so this form cannot carry sugar today (see crate docs); on valid
/// Rust it is a pass-through, kept as a future-proof slot.
#[proc_macro_attribute]
pub fn cia(_attr: TokenStream, item: TokenStream) -> TokenStream {
    rewrite(item)
}

/// The shared engine behind [`cai`] and [`cia`]: run the sugar transformation
/// and, if `~` sugar was produced, prefix the trait import.
fn rewrite(stream: TokenStream) -> TokenStream {
    let (stream, needs_assign_import) = transform(stream);
    let mut out: Vec<TokenTree> = Vec::new();
    if needs_assign_import {
        out.extend(use_anonymous_assign());
    }
    out.extend(stream);
    TokenStream::from_iter(out)
}

// ---------------------------------------------------------------------------
// token construction helpers
// ---------------------------------------------------------------------------

fn ident(name: &str) -> TokenTree {
    TokenTree::Ident(Ident::new(name, Span::call_site()))
}

fn punct(c: char, spacing: Spacing) -> TokenTree {
    TokenTree::Punct(Punct::new(c, spacing))
}

/// `::` as two joint colons (joint keeps them adjacent and stuck to the
/// following identifier, so the rendered path needs no guessing).
fn path_sep() -> Vec<TokenTree> {
    vec![punct(':', Spacing::Joint), punct(':', Spacing::Joint)]
}

/// Build `use ::cia::CustomAssign as _;` (anonymous, duplicate-safe).
fn use_anonymous_assign() -> Vec<TokenTree> {
    let mut v = vec![ident("use")];
    v.extend(path_sep());
    v.push(ident("cia"));
    v.extend(path_sep());
    v.push(ident("CustomAssign"));
    v.push(ident("as"));
    // `_` is represented as an Ident in proc_macro token streams (Punct::new
    // rejects the character), and `Ident::new("_", ..)` round-trips it.
    v.push(ident("_"));
    v.push(punct(';', Spacing::Alone));
    v
}

// ---------------------------------------------------------------------------
// the transformation
// ---------------------------------------------------------------------------

/// Walk `stream` as a statement sequence: split on top-level `;`, recurse
/// into every brace/paren group, rewrite sugar statements. Returns the
/// rewritten stream plus whether `~` sugar (needing the trait import) was
/// found anywhere.
fn transform(stream: TokenStream) -> (TokenStream, bool) {
    let mut assign = false;
    let mut out: Vec<TokenTree> = Vec::new();
    let mut cur: Vec<TokenTree> = Vec::new();
    for tt in stream {
        match tt {
            TokenTree::Group(g) => {
                let d = g.delimiter();
                if d == Delimiter::Brace || d == Delimiter::Parenthesis {
                    // statement context: recurse. brackets are copied verbatim
                    // (a `;` inside `[1; 10]` must not split the statement).
                    let (inner, a) = transform(g.stream());
                    assign |= a;
                    cur.push(TokenTree::Group(Group::new(d, inner)));
                } else {
                    cur.push(TokenTree::Group(g));
                }
            }
            TokenTree::Punct(p) if p.as_char() == ';' => {
                let (stmt, a) = transform_statement(std::mem::take(&mut cur));
                assign |= a;
                out.extend(stmt);
                out.push(TokenTree::Punct(p));
            }
            other => cur.push(other),
        }
    }
    if !cur.is_empty() {
        let (stmt, a) = transform_statement(cur);
        assign |= a;
        out.extend(stmt);
    }
    (TokenStream::from_iter(out), assign)
}

/// Rewrite one accumulated statement (tokens without its trailing `;`).
///
/// Sugar detection is purely at token level: a `:` punct immediately followed
/// by an `=` punct is `:=`; a `~` punct is `~`. No fragment matchers, so
/// sugar nested anywhere inside the statement is already handled by the
/// group recursion in [`transform`] -- and the rhs is re-walked as well, to
/// also catch flat sugar like `a := b := c` (groups are idempotent to
/// re-walk).
fn transform_statement(cur: Vec<TokenTree>) -> (Vec<TokenTree>, bool) {
    let mut sugar: Option<(usize, bool)> = None; // (index of first sugar token, is `:=`)
    for i in 0..cur.len() {
        if let TokenTree::Punct(p) = &cur[i] {
            let c = p.as_char();
            if c == '~' {
                sugar = Some((i, false));
                break;
            }
            if c == ':'
                && matches!(cur.get(i + 1), Some(TokenTree::Punct(p2)) if p2.as_char() == '=')
            {
                sugar = Some((i, true));
                break;
            }
        }
    }
    let (pos, is_init) = match sugar {
        Some(x) => x,
        None => return (cur, false),
    };
    let skip = if is_init { 2 } else { 1 };
    let lhs: Vec<TokenTree> = cur[..pos].to_vec();
    let rhs: Vec<TokenTree> = cur[pos + skip..].to_vec();
    let (rhs_stream, rhs_assign) = transform(TokenStream::from_iter(rhs));
    let mut out = lhs;
    if is_init {
        // lhs = ::cia::CustomInitialize::custom_initialize(rhs)
        out.push(punct('=', Spacing::Alone));
        out.extend(path_sep());
        out.push(ident("cia"));
        out.extend(path_sep());
        out.push(ident("CustomInitialize"));
        out.extend(path_sep());
        out.push(ident("custom_initialize"));
        out.push(TokenTree::Group(Group::new(Delimiter::Parenthesis, rhs_stream)));
        (out, rhs_assign)
    } else {
        // lhs.custom_assign(rhs)
        out.push(punct('.', Spacing::Alone));
        out.push(ident("custom_assign"));
        out.push(TokenTree::Group(Group::new(Delimiter::Parenthesis, rhs_stream)));
        (out, true)
    }
}
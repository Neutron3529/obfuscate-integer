/*
    cia -- Custom Initialize & Assign.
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
//! `cia` -- Custom Initialize & Assign.
//!
//! This crate holds the two traits that back the `:=` / `~` sugar, plus the
//! blanket fallback impls that make the sugar work on ordinary types. It also
//! re-exports the sugar macros -- `cai!` (function-like) and `#[cia]`
//! (attribute) -- from `cia_macros`, so one `cia` dependency gives you both
//! the traits and the macros.
//!
//! - [`CustomInitialize`] backs `x := v` / `let x: T := v`, expanded to
//!   `x = CustomInitialize::custom_initialize(v)`.
//! - [`CustomAssign`] backs `x ~ v`, expanded to `x.custom_assign(v)`.
//!
//! Types that need custom behavior (e.g. the obfuscated `Oi32` / `Ou64`
//! integers of `obfuscate-integer`) implement these traits directly; their
//! impls take precedence over the blanket impls below for the exact types.
//!
//! The traits are stable-only: they use no `#![feature]` gates. (The crate
//! itself depends on `cia_macros` solely to re-export the sugar macros.)
//!
//! # Example
//! ```
//! use cia::{CustomAssign, CustomInitialize};
//!
//! struct Wrap(i32);
//!
//! impl CustomInitialize<i32> for Wrap {
//!     fn custom_initialize(rhs: i32) -> Self {
//!         Wrap(rhs.wrapping_add(1))
//!     }
//! }
//!
//! impl CustomAssign<i32> for Wrap {
//!     fn custom_assign(&mut self, rhs: i32) {
//!         self.0 = self.0.wrapping_mul(rhs);
//!     }
//! }
//!
//! let mut w = Wrap::custom_initialize(4); // like `let w: Wrap := 4;`
//! w.custom_assign(3); // like `w ~ 3;`
//! assert_eq!(w.0, 15);
//! // Blanket impls cover ordinary types:
//! let mut n = 5i32;
//! n.custom_assign(2); // plain assignment
//! assert_eq!(n, 2);
//! ```

// Re-export the sugar macros so a single `cia` dependency provides both the
// traits and the `cai!` / `#[cia]` macros.
pub use cia_macros::{cai, cia};

/// Bind to the `lhs ~ rhs;` sugar expanded by the `cai!` / `#[cia]` macros.
pub trait CustomAssign<Rhs = Self> {
    /// Assign `rhs` into `self` following the type's custom rules.
    fn custom_assign(&mut self, rhs: Rhs);
}

/// Bind to the `lhs := rhs;` / `let x: T := v;` sugar expanded by the `cai!`
/// / `#[cia]` macros.
pub trait CustomInitialize<Rhs = Self> {
    /// Build a `Self` from `rhs` following the type's custom rules.
    fn custom_initialize(rhs: Rhs) -> Self;
}

// ---------------------------------------------------------------------------
// Blanket fallback impls: make `~` / `:=` work on ordinary types.
// These are plain impls (no `default`, no specialization): the six Rhs shapes
// below are mutually exclusive, and downstream crates may add more specific
// impls for their own types on top.
// ---------------------------------------------------------------------------

impl<T> CustomAssign<T> for T {
    #[inline(always)]
    fn custom_assign(&mut self, rhs: T) {
        *self = rhs;
    }
}

impl<T: Copy> CustomAssign<&T> for T {
    #[inline(always)]
    fn custom_assign(&mut self, rhs: &T) {
        *self = *rhs;
    }
}

impl<'a, T: CustomAssign<&'a T>> CustomAssign<&'a mut T> for T {
    #[inline(always)]
    fn custom_assign(&mut self, rhs: &'a mut T) {
        self.custom_assign(rhs as &T);
    }
}

impl<T> CustomInitialize<T> for T {
    #[inline(always)]
    fn custom_initialize(rhs: T) -> Self {
        rhs
    }
}

impl<T: Copy> CustomInitialize<&T> for T {
    #[inline(always)]
    fn custom_initialize(rhs: &T) -> Self {
        *rhs
    }
}

impl<'a, T: CustomInitialize<&'a T>> CustomInitialize<&'a mut T> for T {
    #[inline(always)]
    fn custom_initialize(rhs: &'a mut T) -> Self {
        Self::custom_initialize(rhs as &T)
    }
}
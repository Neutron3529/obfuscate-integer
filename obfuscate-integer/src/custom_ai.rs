/*
    obfuscate integer -- against Cheat Engine Users.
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
/// Custom initialize & assign traits.
///
/// Since 0.2.0 these traits live in the standalone `cia` crate and are
/// forwarded from here for backwards compatibility. The `:=` / `~` sugar is
/// provided by the proc macros `cai!` (function-like) and `#[cia]`
/// (attribute) from crate `cia_macros`, re-exported at the crate root as
/// [`cai`](crate::cai) / [`cia`](crate::cia). The function-like `cai!`
/// replaces the old `macro_rules!` `cai!`: it recurses into every nested
/// block instead of using tt-munching rules. See the `cia_macros` docs for
/// the expansion rules and examples.
pub mod custom_ops {
    pub use cia::{CustomAssign, CustomInitialize};
}
pub mod prelude {
    pub use super::{custom_ops::*, Ei32, Eu32, Oi32, Ou32};
}
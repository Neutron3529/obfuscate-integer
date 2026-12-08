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
#[macro_use]
pub mod custom_ops {
    /// Custom Initialize and Assign statement with macro `cai!`
    /// # Example
    /// ```
    /// #[macro_use] // if you want to import the macro
    /// extern crate obfuscate_integer;
    /// use obfuscate_integer::custom_ops::*;
    /// fn main(){
    ///     cai!{
    ///         let _a=1;               // a normal statement
    ///         let mut a:i32 :=0;      // Custom Initialize (let mut a:i32 =CustomInitialize::custom_initialize())
    ///         a+=1;                   // stmt
    ///         println!("{}: cai! works directly in the environment of macro",a);
    ///         for i in 0i32..1{
    ///             let j:i32 :=3;
    ///             println!("{}: cai! also works in for-loop",j-a+i)
    ///         }
    ///         a~2;                    // Custom Assign (bind to `~`)
    ///         if a==2{
    ///             let j:i32 :=1;
    ///             println!("{}: cai! also works in if statement",a+j)
    ///         }
    ///         a.custom_assign(6i32);  // expr with no ending semicolon
    ///         if a==1i32{
    ///         }else{
    ///             let j:i32 :=2;
    ///             println!("{}: cai! also works in if statement with `else` clause, empty block, etc.",a-j)
    ///         }
    ///         while a!=1{
    ///             a:=1;               // := could be used without let clause.
    ///             println!("5: cai! also works in while statement.")
    ///         }
    ///         loop{
    ///             println!("{}: cai! also works in loop statement.",a+5);
    ///             break {
    ///                 let b:i32 := 7 ;
    ///                 println!("{}: cai! also works in loop statement.",b) ;
    ///                 b
    ///             }
    ///         }
    ///         println!("{}: as a special remainder, cai does not works in closure nor blocks in a statement that is not mentioned above.",a+7)
    ///     }
    /// }
    /// ```
    #[macro_export]
    macro_rules! cai {
        (@expr_block ($($ex:tt)+) =>  { $($b1:tt)* } else  { $($b2:tt)* } $($tail:tt)*) =>{
            $($ex)+ {
                cai!($($b1)*);
            }else{
                cai!($($b2)*);
            }
            cai!($($tail)*)
        };
        (@expr_block ($($ex:tt)+) => { $($b1:tt)* } $($tail:tt)*) =>{
            $($ex)+ {
                cai!($($b1)*);
            }
            cai!($($tail)*)
        };
        ({ $($b1:tt)* } $($tail:tt)*) =>{
            {
                cai!($($b1)*);
            };
            cai!($($tail)*)
        };
        (@split_exp_block ($($ex:tt)+) => { $($b:tt)* } $($tail:tt)*) => {
            cai!(@expr_block ($($ex)+) => {$($b)*} $($tail)*)
        };
        (@split_exp_block ($($ex:tt)+) => $t:tt $($tail:tt)*) => {
            cai!(@split_exp_block ($($ex)+ $t) => $($tail)*)
        };
        (if $t:tt $($tail:tt)*) => {
            cai!(@split_exp_block (if $t) => $($tail)*)
        };
        (while $t:tt $($tail:tt)*) => {
            cai!(@split_exp_block (while $t) => $($tail)*)
        };
        // Value-preserving `break` (no tail): split the block at the LAST top-level `;`
        // with a token walker. The statement prefix goes back through cai! in statement
        // position (statement-shaped expansions are rejected in expression position),
        // and the trailing segment re-emits as the break value. A one-pattern rule like
        // `(break { $($pre:tt)* ; $last:expr })` is rejected by rustc ("local ambiguity":
        // a tt repetition can also match the `;` itself), hence the walker. Must come
        // BEFORE the with-tail rule, which would otherwise match an empty `$tail`.
        (break { $($b:tt)* }) => {
            cai!(@break_walk () () $($b)*)
        };
        // walker: on a top-level `;`, move the current segment into the prefix (the `;`
        // stays in the prefix so cai!'s statement rules keep their separators)
        (@break_walk ($($pre:tt)*) ($($cur:tt)*) ; $($rest:tt)*) => {
            cai!(@break_walk ($($pre)* $($cur)* ;) () $($rest)*)
        };
        // walker: copy any other token into the current segment
        (@break_walk ($($pre:tt)*) ($($cur:tt)*) $t:tt $($rest:tt)*) => {
            cai!(@break_walk ($($pre)*) ($($cur)* $t) $($rest)*)
        };
        // walker done: `pre` holds the statement prefix, `cur` the trailing value segment
        (@break_walk ($($pre:tt)*) ($($cur:tt)*) ) => {
            break { cai!($($pre)*); $($cur)* }
        };
        (break { $($b:tt)* } $($tail:tt)*) => {
            break { cai!($($b)*); };
            cai!($($tail)*)
        };
        (loop { $($b:tt)* } $($tail:tt)*) => {
            loop { cai!($($b)*); } ;
            cai!($($tail)*)
        };
        (for $t:tt $($tail:tt)*) => {
            cai!(@split_exp_block (for $t) => $($tail)*)
        };
        ({ $($b:tt)* } $($tail:tt)*) => {
            { cai!($($b:tt)*) }
            cai!($($tail)*)
        };
        ($id:ident ~ $ex:expr; $($tail:tt)*) => {
            $id.custom_assign(cai!($ex));
            cai!($($tail)*)
        };
        ($($id:ident)+ $(: $type:ty)? : = $ex:expr; $($tail:tt)*) => {
            $($id)+ $(: $type)? = CustomInitialize::custom_initialize(cai!($ex));
            cai!($($tail)*)
        };
        // `let <ids>[: type]? = <expr>;` — the <expr> may contain cai! sugar (`:=`, `~`)
        // nested inside its blocks (e.g. `let res = loop { ... break { let b:i32 := 7; b } };`).
        // This rule MUST come before the `stmt` rule below: the `stmt`/`expr` fragment
        // matchers parse ahead, choke on such sugar and surface a hard error, which would
        // prevent any later rule from being tried. Matching here is pure token-tree level:
        // the walker collects the rhs up to the first top-level `;` (nested `;` hide inside
        // delimiter groups), then hands the rhs to `@expr_of` for expression-position-safe
        // processing.
        (let $($id:ident)+ $(: $type:ty)? = $($rest:tt)*) => {
            cai!(@let_walk (let $($id)+ $(: $type)? =) () $($rest)*)
        };
        // walker: first top-level `;` ends the rhs; emit the let statement, recurse on the tail
        (@let_walk ($($head:tt)*) ($($out:tt)*) ; $($tail:tt)*) => {
            $($head)* cai!(@expr_of $($out)*);
            cai!($($tail)*)
        };
        // walker: anything else is copied through verbatim
        (@let_walk ($($head:tt)*) ($($out:tt)*) $t:tt $($rest:tt)*) => {
            cai!(@let_walk ($($head)*) ($($out)* $t) $($rest)*)
        };
        // `@expr_of`: process a `let` rhs as a single expression.
        // A `loop { ... }` body is a statement sequence; cai! processes it in statement
        // position (the trailing `;` keeps the inner `cai!` call out of expression
        // position, where a statement-shaped expansion would be rejected). The loop's
        // value flows out through `break { ... }`.
        (@expr_of loop { $($b:tt)* }) => {
            loop { cai!($($b)*); }
        };
        // any other rhs is already valid Rust (no cai! sugar in it): pass through verbatim.
        (@expr_of $($t:tt)*) => {
            $($t)*
        };
        ($st:stmt; $($tail:tt)*) => {
            $st
            cai!($($tail)*)
        };
        ($ex:expr) => {
            $ex
        };
        () => {};
    }
    /// this trait is mainly for the incoming CustomAssign stmt `a~b` implemented by my incoming marco cai!
    pub trait CustomAssign<Rhs=Self>{ // bind to a~b
        fn custom_assign(&mut self, rhs:Rhs); // a~b means a.custom_assign(b)
    }
    /// this trait is mainly for the incoming CustomInitialize stmt `let a:Type :=b` implemented by my incoming marco cai!
    pub trait CustomInitialize<Rhs=Self>{ // bind to a:=b
        fn custom_initialize(rhs:Rhs)->Self; // a:=b means a=<type of a>::custom_initialize(rhs);
    }
    impl<T> CustomAssign<T> for T{
        #[inline(always)]
        default fn custom_assign(&mut self, rhs:T){
            *self=rhs
        }
    }
    impl<T:Copy> CustomAssign<&T> for T{
        #[inline(always)]
        default fn custom_assign(&mut self, rhs:&T){
            *self=*rhs
        }
    }
    impl<'a,T:CustomAssign<&'a T>> CustomAssign<&'a mut T> for T{
        #[inline(always)]
        default fn custom_assign(&mut self, rhs:&'a mut T){
            self.custom_assign(rhs as &T)
        }
    }
    impl<T> CustomInitialize<T> for T{
        #[inline(always)]
        default fn custom_initialize(rhs:T)->Self{
            rhs
        }
    }
    impl<T:Copy> CustomInitialize<&T> for T{
        #[inline(always)]
        default fn custom_initialize(rhs:&T)->Self{
            *rhs
        }
    }
    impl<'a,T:CustomInitialize<&'a T>> CustomInitialize<&'a mut T> for T{
        #[inline(always)]
        default fn custom_initialize(rhs:&'a mut T)->Self{
            Self::custom_initialize(rhs as &T)
        }
    }
}
pub mod prelude {
    pub use super::{Oi32,Ei32,Ou32,Eu32,custom_ops::*};
}

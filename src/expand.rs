#![feature(prelude_import)]
//! This is a crate for test purpose, which may stop most Cheat Engine (and other variants)
//! program scanning for the relative address, and thus stop further modification.
//! most of the type here provided start with an 'O' and the remain parts are the same to its actual kind
//! e.g., `Oi32` is actually an obfuscate `i32`
//! actually for most Cheat Engine user, it is difficult even modify a very simple program with Oi32
//! # license: GPL-v3 or later
//! # Examples
//! ```no_run
//! #![feature(bench_black_box)]
//! use std::hint::black_box;
//! #[macro_use] // if you want to import the macro
//! extern crate obfuscate_integer;
//! use obfuscate_integer::*;
//! fn main(){cai!{
//!     let mut player_hp:Oi32:=500000;
//!     let mut enemy_hp:Oi32:=1000000;
//!     let mut round:Oi16:=0;
//!     let now=std::time::Instant::now();
//!     loop{
//!         round+=1;
//!         enemy_hp-=1;
//!         if enemy_hp<0 {break}
//!         player_hp-=1;
//!         if player_hp<0 {break}
//!     }
//!     println!("execute 5000000 loops, cost {:?}",now.elapsed());
//!     let mut player_hp:Oi32:=500000;
//!     let mut enemy_hp:Oi32:=1000000;
//!     let mut round:Oi16:=0;
//!     let now=std::time::Instant::now();
//!     loop{
//!         round+=black_box(1);
//!         enemy_hp-=black_box(1);
//!         if enemy_hp<0 {break}
//!         player_hp-=black_box(1);
//!         if player_hp<0 {break}
//!     }
//!     println!("execute 5000000 loops, cost {:?}",now.elapsed());
//!     let mut stdin = std::io::stdin();
//!     let mut player_hp:Oi32:=500000;
//!     let mut enemy_hp:Oi32:=1000000;
//!     let mut round:Oi16:=0;
//!     let mut buffer = String::new();
//!     } // at least 0.1.0, `cai!` does not support complicated instructions like the following one. it might be solved in future versions.
//!     if loop{
//!         round+=1;
//!         println!("Round {} is comming, player's hp is {} and enemy's hp is {}. Press `Enter` to continue.",&round,&player_hp,&enemy_hp);
//!         stdin.read_line(&mut buffer).unwrap();
//!         buffer.clear();
//!         enemy_hp-=1;
//!         if enemy_hp<0 {break true}
//!         player_hp-=1;
//!         if player_hp<0 {break false}
//!     }{
//!         println!("You win!");
//!     }else{
//!         println!("You dead.");
//!     }
//! }
//! ```
//! # Restrictions
//! program must be compiled with `overflow-checks = false`, since Debug mode could not handle the highly possible wrapping ops.
//! using std::hint::black_box, it is not difficult figure out that Oi32 makes program run 100x slower than using i32
//! thus, do not use Oi* or Ou* dealing massive calculations.
//! for normal (e.g., gaming) use, that is acceptable.
#![feature(specialization)]
#![allow(incomplete_features)]
#![allow(overflowing_literals)]
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
#[macro_use]
pub mod custom_ops {
    /// this trait is mainly for the incoming CustomAssign stmt `a~b` implemented by my incoming marco cai!
    pub trait CustomAssign<Rhs = Self> {
        fn custom_assign(&mut self, rhs: Rhs);
    }
    /// this trait is mainly for the incoming CustomInitialize stmt `let a:Type :=b` implemented by my incoming marco cai!
    pub trait CustomInitialize<Rhs = Self> {
        fn custom_initialize(rhs: Rhs) -> Self;
    }
    impl<T> CustomAssign<T> for T {
        #[inline(always)]
        default fn custom_assign(&mut self, rhs: T) {
            *self = rhs;
        }
    }
    impl<T: Copy> CustomAssign<&T> for T {
        #[inline(always)]
        default fn custom_assign(&mut self, rhs: &T) {
            *self = *rhs;
        }
    }
    impl<'a, T: CustomAssign<&'a T>> CustomAssign<&'a mut T> for T {
        #[inline(always)]
        default fn custom_assign(&mut self, rhs: &'a mut T) {
            self.custom_assign(rhs as &T)
        }
    }
    impl<T> CustomInitialize<T> for T {
        #[inline(always)]
        default fn custom_initialize(rhs: T) -> Self {
            rhs
        }
    }
    impl<T: Copy> CustomInitialize<&T> for T {
        #[inline(always)]
        default fn custom_initialize(rhs: &T) -> Self {
            *rhs
        }
    }
    impl<'a, T: CustomInitialize<&'a T>> CustomInitialize<&'a mut T> for T {
        #[inline(always)]
        default fn custom_initialize(rhs: &'a mut T) -> Self {
            Self::custom_initialize(rhs as &T)
        }
    }
}
pub mod prelude {
    pub use super::{Oi32, Ei32, Ou32, Eu32, custom_ops::*};
}
pub use crate::custom_ops::{CustomAssign, CustomInitialize};
pub mod oei8 {
    use std::ops::*;
    use crate::custom_ops::{CustomInitialize, CustomAssign};
    static MAGIC: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(
        (7895123i128 | (7895123i128 << 60)) as usize,
    );
    ///Ei8 is the basic storage unit of Oi8
    /// it would prevent Cheat Engine from figure out what is changed, thus stop Cheat Engine
    /// modify the value.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub enum Ei8 {
        SS(i8, i8),
        SC(i8, Oi8),
        CS(Oi8, i8),
        CC(Oi8, Oi8),
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Ei8 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            match self {
                Self::SS(__self_0, __self_1) => {
                    Ei8::SS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    Ei8::SC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    Ei8::CS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    Ei8::CC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Ei8 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            match self {
                Self::SS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SC",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CC",
                        __self_0,
                        &__self_1,
                    )
                }
            }
        }
    }
    ///Oi8 is the obfuscate version of i8
    /// it acts quite like the original primitive type, but will prevent most Cheat Engine user
    /// from modifying it unless they are very familar with both Rust program and your code.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub struct Oi8 {
        pub status: i8,
        pub val: Box<Ei8>,
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Oi8 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            Oi8 {
                status: ::core::clone::Clone::clone(&self.status),
                val: ::core::clone::Clone::clone(&self.val),
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Oi8 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(
                f,
                "Oi8 status val",
                &self.status,
                &&self.val,
            )
        }
    }
    impl Ei8 {
        fn _magic() -> i8 {
            let a = ();
            &a as *const () as i8
        }
        fn magic() -> i8 {
            use std::sync::atomic::Ordering::Relaxed;
            let c = MAGIC.load(Relaxed);
            let next = c.wrapping_mul(c.wrapping_add(1)).wrapping_mul(6).wrapping_add(1);
            let next = if next == c { Self::_magic() as usize } else { next };
            MAGIC.store(next, Relaxed);
            c as i8
        }
        #[inline(always)]
        fn new_basic(val: i8) -> Self {
            let m = Self::magic().wrapping_mul(val);
            Self::SS(m, val ^ m)
        }
        #[inline(always)]
        fn new_sc(val: i8, c2: Oi8) -> Self {
            Self::SC(val ^ c2.value(), c2)
        }
        #[inline(always)]
        fn new_cs(mut val: i8, c1: Oi8) -> Self {
            val ^= c1.value();
            Self::CS(c1, val)
        }
        #[inline(always)]
        fn new_cc(c1: Oi8, c2: Oi8) -> Self {
            Self::CC(c1, c2)
        }
        #[inline(always)]
        fn value(&self) -> i8 {
            match self {
                Self::SS(a, b) => a ^ b,
                Self::SC(a, b) => a ^ b.value(),
                Self::CS(a, b) => a.value() ^ b,
                Self::CC(a, b) => a.value() ^ b.value(),
            }
        }
    }
    impl Oi8 {
        pub const MAGIC: i8 = (7895123i128 | (7895123i128 << 60)) as i8;
        #[inline(always)]
        pub fn new_basic(val: i8) -> Self {
            let m = Ei8::magic() ^ val;
            Self {
                status: m ^ val,
                val: Box::new(Ei8::new_basic(val)),
            }
        }
        #[inline(always)]
        pub fn new_cs(val: i8, c1: Self) -> Self {
            let m = Ei8::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Ei8::new_cs(val, c1)),
            }
        }
        #[inline(always)]
        pub fn new_sc(val: i8, c2: Self) -> Self {
            let m = Ei8::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Ei8::new_sc(val, c2)),
            }
        }
        #[inline(always)]
        pub fn new(val: i8) -> Self {
            let m = Ei8::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Ei8::new_cc(Self::new_basic(val ^ m), Self::new_basic(m))),
            }
        }
        #[inline(always)]
        pub fn new_cssc(val: i8) -> Self {
            let m = Ei8::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(
                    Ei8::new_cc(
                        Self::new_cs(val ^ m, Self::new_basic(m ^ val ^ Self::MAGIC)),
                        Self::new_sc(m, Self::new_basic(val ^ Self::MAGIC)),
                    ),
                ),
            }
        }
        #[inline(always)]
        pub fn from_raw(tuple: (i8, Ei8)) -> Self {
            Self {
                status: tuple.0,
                val: Box::new(tuple.1),
            }
        }
        #[inline(always)]
        pub fn into_raw(self) -> (i8, Ei8) {
            (self.status, *self.val)
        }
        #[inline(always)]
        pub fn value(&self) -> i8 {
            self.val.value()
        }
        pub fn assign(&mut self, mut val: i8) {
            if self.status & 31 == 0 {
                let tmp = 3511 as i8 + self.value().wrapping_mul(Self::MAGIC);
                self.status += tmp & (-32i128) as i8;
                val ^= self.value() ^ tmp;
                match *self.val {
                    Ei8::SS(ref mut a, ref mut b) => {
                        *a ^= val;
                        *b ^= tmp;
                    }
                    Ei8::SC(ref mut a, ref mut b) | Ei8::CS(ref mut b, ref mut a) => {
                        *a ^= val;
                        b.assign(tmp ^ b.value())
                    }
                    Ei8::CC(ref mut a, ref mut b) => {
                        a.assign(val ^ a.value());
                        b.assign(tmp ^ b.value())
                    }
                }
            } else {
                val ^= self.value();
                if self.status & 32 == 0 {
                    match *self.val {
                        Ei8::SS(ref mut a, _) | Ei8::SC(ref mut a, _) => *a ^= val,
                        Ei8::CS(ref mut a, _) | Ei8::CC(ref mut a, _) => {
                            a.assign(val ^ a.value())
                        }
                    }
                } else {
                    match *self.val {
                        Ei8::SS(_, ref mut a) | Ei8::CS(_, ref mut a) => *a ^= val,
                        Ei8::SC(_, ref mut a) | Ei8::CC(_, ref mut a) => {
                            a.assign(val ^ a.value())
                        }
                    }
                }
            }
            self.status += Self::MAGIC;
        }
    }
    impl std::fmt::Display for Oi8 {
        #[inline(always)]
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
            self.value().fmt(f)
        }
    }
    impl CustomAssign<i8> for Oi8 {
        #[inline(always)]
        fn custom_assign(&mut self, rhs: i8) {
            self.assign(rhs);
        }
    }
    impl CustomInitialize<i8> for Oi8 {
        #[inline(always)]
        fn custom_initialize(rhs: i8) -> Self {
            Self::new(rhs)
        }
    }
    default impl<T: Into<i8>> CustomAssign<T> for Oi8 {
        #[inline(always)]
        default fn custom_assign(&mut self, rhs: T) {
            self.assign(rhs.into());
        }
    }
    default impl<T: Into<i8>> CustomInitialize<T> for Oi8 {
        #[inline(always)]
        default fn custom_initialize(rhs: T) -> Self {
            Self::new(rhs.into())
        }
    }
    impl<T> AddAssign<T> for Oi8
    where
        i8: Add<T, Output = i8>,
    {
        #[inline(always)]
        fn add_assign(&mut self, rhs: T) {
            self.assign(self.value().add(rhs))
        }
    }
    impl AddAssign for Oi8 {
        #[inline(always)]
        fn add_assign(&mut self, rhs: Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl AddAssign<&Oi8> for Oi8 {
        #[inline(always)]
        fn add_assign(&mut self, rhs: &Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl Add<Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn add(self, rhs: Oi8) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn add(self, rhs: Oi8) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn add(self, rhs: Oi8) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn add(self, rhs: &Oi8) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn add(self, rhs: &Oi8) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn add(self, rhs: &Oi8) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn add(self, rhs: &mut Oi8) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn add(self, rhs: &mut Oi8) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn add(self, rhs: &mut Oi8) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn add(self, rhs: i8) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn add(self, rhs: i8) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn add(self, rhs: i8) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<&i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn add(self, rhs: &i8) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn add(self, rhs: &i8) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn add(self, rhs: &i8) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn add(self, rhs: &mut i8) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn add(self, rhs: &mut i8) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn add(self, rhs: &mut i8) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl<T> SubAssign<T> for Oi8
    where
        i8: Sub<T, Output = i8>,
    {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: T) {
            self.assign(self.value().sub(rhs))
        }
    }
    impl SubAssign for Oi8 {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl SubAssign<&Oi8> for Oi8 {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: &Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl Sub<Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn sub(self, rhs: Oi8) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn sub(self, rhs: Oi8) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn sub(self, rhs: Oi8) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn sub(self, rhs: &Oi8) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn sub(self, rhs: &Oi8) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn sub(self, rhs: &Oi8) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn sub(self, rhs: &mut Oi8) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn sub(self, rhs: &mut Oi8) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn sub(self, rhs: &mut Oi8) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn sub(self, rhs: i8) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn sub(self, rhs: i8) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn sub(self, rhs: i8) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<&i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn sub(self, rhs: &i8) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn sub(self, rhs: &i8) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn sub(self, rhs: &i8) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn sub(self, rhs: &mut i8) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn sub(self, rhs: &mut i8) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn sub(self, rhs: &mut i8) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl<T> MulAssign<T> for Oi8
    where
        i8: Mul<T, Output = i8>,
    {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: T) {
            self.assign(self.value().mul(rhs))
        }
    }
    impl MulAssign for Oi8 {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl MulAssign<&Oi8> for Oi8 {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: &Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl Mul<Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn mul(self, rhs: Oi8) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn mul(self, rhs: Oi8) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn mul(self, rhs: Oi8) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn mul(self, rhs: &Oi8) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn mul(self, rhs: &Oi8) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn mul(self, rhs: &Oi8) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn mul(self, rhs: &mut Oi8) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn mul(self, rhs: &mut Oi8) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn mul(self, rhs: &mut Oi8) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn mul(self, rhs: i8) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn mul(self, rhs: i8) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn mul(self, rhs: i8) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<&i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn mul(self, rhs: &i8) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn mul(self, rhs: &i8) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn mul(self, rhs: &i8) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn mul(self, rhs: &mut i8) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn mul(self, rhs: &mut i8) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn mul(self, rhs: &mut i8) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl<T> DivAssign<T> for Oi8
    where
        i8: Div<T, Output = i8>,
    {
        #[inline(always)]
        fn div_assign(&mut self, rhs: T) {
            self.assign(self.value().div(rhs))
        }
    }
    impl DivAssign for Oi8 {
        #[inline(always)]
        fn div_assign(&mut self, rhs: Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl DivAssign<&Oi8> for Oi8 {
        #[inline(always)]
        fn div_assign(&mut self, rhs: &Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl Div<Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn div(self, rhs: Oi8) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn div(self, rhs: Oi8) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn div(self, rhs: Oi8) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn div(self, rhs: &Oi8) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn div(self, rhs: &Oi8) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn div(self, rhs: &Oi8) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn div(self, rhs: &mut Oi8) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn div(self, rhs: &mut Oi8) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn div(self, rhs: &mut Oi8) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn div(self, rhs: i8) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn div(self, rhs: i8) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn div(self, rhs: i8) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<&i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn div(self, rhs: &i8) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn div(self, rhs: &i8) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn div(self, rhs: &i8) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn div(self, rhs: &mut i8) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn div(self, rhs: &mut i8) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn div(self, rhs: &mut i8) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl<T> RemAssign<T> for Oi8
    where
        i8: Rem<T, Output = i8>,
    {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: T) {
            self.assign(self.value().rem(rhs))
        }
    }
    impl RemAssign for Oi8 {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl RemAssign<&Oi8> for Oi8 {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: &Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl Rem<Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn rem(self, rhs: Oi8) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn rem(self, rhs: Oi8) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn rem(self, rhs: Oi8) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn rem(self, rhs: &Oi8) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn rem(self, rhs: &Oi8) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn rem(self, rhs: &Oi8) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn rem(self, rhs: &mut Oi8) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn rem(self, rhs: &mut Oi8) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn rem(self, rhs: &mut Oi8) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn rem(self, rhs: i8) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn rem(self, rhs: i8) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn rem(self, rhs: i8) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<&i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn rem(self, rhs: &i8) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn rem(self, rhs: &i8) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn rem(self, rhs: &i8) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn rem(self, rhs: &mut i8) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn rem(self, rhs: &mut i8) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn rem(self, rhs: &mut i8) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl<T> ShlAssign<T> for Oi8
    where
        i8: Shl<T, Output = i8>,
    {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: T) {
            self.assign(self.value().shl(rhs))
        }
    }
    impl ShlAssign for Oi8 {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl ShlAssign<&Oi8> for Oi8 {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl Shl<Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shl(self, rhs: Oi8) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shl(self, rhs: Oi8) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shl(self, rhs: Oi8) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shl(self, rhs: &Oi8) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shl(self, rhs: &Oi8) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shl(self, rhs: &Oi8) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shl(self, rhs: &mut Oi8) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shl(self, rhs: &mut Oi8) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shl(self, rhs: &mut Oi8) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shl(self, rhs: i8) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shl(self, rhs: i8) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shl(self, rhs: i8) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<&i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shl(self, rhs: &i8) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shl(self, rhs: &i8) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shl(self, rhs: &i8) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shl(self, rhs: &mut i8) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shl(self, rhs: &mut i8) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shl(self, rhs: &mut i8) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl<T> ShrAssign<T> for Oi8
    where
        i8: Shr<T, Output = i8>,
    {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: T) {
            self.assign(self.value().shr(rhs))
        }
    }
    impl ShrAssign for Oi8 {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl ShrAssign<&Oi8> for Oi8 {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl Shr<Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shr(self, rhs: Oi8) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shr(self, rhs: Oi8) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shr(self, rhs: Oi8) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shr(self, rhs: &Oi8) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shr(self, rhs: &Oi8) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shr(self, rhs: &Oi8) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shr(self, rhs: &mut Oi8) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shr(self, rhs: &mut Oi8) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shr(self, rhs: &mut Oi8) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shr(self, rhs: i8) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shr(self, rhs: i8) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shr(self, rhs: i8) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<&i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shr(self, rhs: &i8) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shr(self, rhs: &i8) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shr(self, rhs: &i8) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shr(self, rhs: &mut i8) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shr(self, rhs: &mut i8) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn shr(self, rhs: &mut i8) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl<T> BitAndAssign<T> for Oi8
    where
        i8: BitAnd<T, Output = i8>,
    {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: T) {
            self.assign(self.value().bitand(rhs))
        }
    }
    impl BitAndAssign for Oi8 {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAndAssign<&Oi8> for Oi8 {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAnd<Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitand(self, rhs: Oi8) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitand(self, rhs: Oi8) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitand(self, rhs: Oi8) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitand(self, rhs: &Oi8) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitand(self, rhs: &Oi8) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitand(self, rhs: &Oi8) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitand(self, rhs: &mut Oi8) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitand(self, rhs: &mut Oi8) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitand(self, rhs: &mut Oi8) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitand(self, rhs: i8) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitand(self, rhs: i8) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitand(self, rhs: i8) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<&i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitand(self, rhs: &i8) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitand(self, rhs: &i8) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitand(self, rhs: &i8) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitand(self, rhs: &mut i8) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitand(self, rhs: &mut i8) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitand(self, rhs: &mut i8) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl<T> BitOrAssign<T> for Oi8
    where
        i8: BitOr<T, Output = i8>,
    {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitor(rhs))
        }
    }
    impl BitOrAssign for Oi8 {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOrAssign<&Oi8> for Oi8 {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOr<Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitor(self, rhs: Oi8) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitor(self, rhs: Oi8) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitor(self, rhs: Oi8) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitor(self, rhs: &Oi8) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitor(self, rhs: &Oi8) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitor(self, rhs: &Oi8) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitor(self, rhs: &mut Oi8) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitor(self, rhs: &mut Oi8) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitor(self, rhs: &mut Oi8) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitor(self, rhs: i8) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitor(self, rhs: i8) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitor(self, rhs: i8) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<&i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitor(self, rhs: &i8) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitor(self, rhs: &i8) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitor(self, rhs: &i8) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitor(self, rhs: &mut i8) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitor(self, rhs: &mut i8) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitor(self, rhs: &mut i8) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl<T> BitXorAssign<T> for Oi8
    where
        i8: BitXor<T, Output = i8>,
    {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitxor(rhs))
        }
    }
    impl BitXorAssign for Oi8 {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXorAssign<&Oi8> for Oi8 {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXor<Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitxor(self, rhs: Oi8) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitxor(self, rhs: Oi8) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitxor(self, rhs: Oi8) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitxor(self, rhs: &Oi8) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitxor(self, rhs: &Oi8) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitxor(self, rhs: &Oi8) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Oi8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Oi8) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Oi8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Oi8) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Oi8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Oi8) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitxor(self, rhs: i8) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitxor(self, rhs: i8) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitxor(self, rhs: i8) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<&i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitxor(self, rhs: &i8) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitxor(self, rhs: &i8) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitxor(self, rhs: &i8) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut i8> for Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitxor(self, rhs: &mut i8) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut i8> for &Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitxor(self, rhs: &mut i8) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut i8> for &mut Oi8 {
        type Output = i8;
        #[inline(always)]
        fn bitxor(self, rhs: &mut i8) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl std::cmp::PartialEq for Oi8 {
        fn eq(&self, rhs: &Self) -> bool {
            self.value() == rhs.value()
        }
        fn ne(&self, rhs: &Self) -> bool {
            self.value() != rhs.value()
        }
    }
    impl std::cmp::Eq for Oi8 {}
    impl std::cmp::PartialEq<i8> for Oi8 {
        fn eq(&self, rhs: &i8) -> bool {
            self.value() == *rhs
        }
    }
    impl std::cmp::PartialEq<Oi8> for i8 {
        fn eq(&self, rhs: &Oi8) -> bool {
            *self == rhs.value()
        }
    }
    impl std::cmp::PartialOrd for Oi8 {
        fn partial_cmp(&self, rhs: &Self) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Self) -> bool {
            self.value() < rhs.value()
        }
        fn le(&self, rhs: &Self) -> bool {
            self.value() <= rhs.value()
        }
        fn gt(&self, rhs: &Self) -> bool {
            self.value() > rhs.value()
        }
        fn ge(&self, rhs: &Self) -> bool {
            self.value() >= rhs.value()
        }
    }
    impl std::cmp::PartialOrd<i8> for Oi8 {
        fn partial_cmp(&self, rhs: &i8) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(rhs)
        }
        fn lt(&self, rhs: &i8) -> bool {
            self.value() < *rhs
        }
        fn le(&self, rhs: &i8) -> bool {
            self.value() <= *rhs
        }
        fn gt(&self, rhs: &i8) -> bool {
            self.value() > *rhs
        }
        fn ge(&self, rhs: &i8) -> bool {
            self.value() >= *rhs
        }
    }
    impl std::cmp::PartialOrd<Oi8> for i8 {
        fn partial_cmp(&self, rhs: &Oi8) -> Option<std::cmp::Ordering> {
            self.partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Oi8) -> bool {
            *self < rhs.value()
        }
        fn le(&self, rhs: &Oi8) -> bool {
            *self <= rhs.value()
        }
        fn gt(&self, rhs: &Oi8) -> bool {
            *self > rhs.value()
        }
        fn ge(&self, rhs: &Oi8) -> bool {
            *self >= rhs.value()
        }
    }
    impl std::cmp::Ord for Oi8 {
        fn cmp(&self, rhs: &Self) -> std::cmp::Ordering {
            self.value().cmp(&rhs.value())
        }
    }
}
pub use oei8::{Oi8, Ei8};
pub mod oei16 {
    use std::ops::*;
    use crate::custom_ops::{CustomInitialize, CustomAssign};
    static MAGIC: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(
        (7895123i128 | (7895123i128 << 60)) as usize,
    );
    ///Ei16 is the basic storage unit of Oi16
    /// it would prevent Cheat Engine from figure out what is changed, thus stop Cheat Engine
    /// modify the value.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub enum Ei16 {
        SS(i16, i16),
        SC(i16, Oi16),
        CS(Oi16, i16),
        CC(Oi16, Oi16),
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Ei16 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            match self {
                Self::SS(__self_0, __self_1) => {
                    Ei16::SS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    Ei16::SC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    Ei16::CS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    Ei16::CC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Ei16 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            match self {
                Self::SS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SC",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CC",
                        __self_0,
                        &__self_1,
                    )
                }
            }
        }
    }
    ///Oi16 is the obfuscate version of i16
    /// it acts quite like the original primitive type, but will prevent most Cheat Engine user
    /// from modifying it unless they are very familar with both Rust program and your code.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub struct Oi16 {
        pub status: i16,
        pub val: Box<Ei16>,
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Oi16 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            Oi16 {
                status: ::core::clone::Clone::clone(&self.status),
                val: ::core::clone::Clone::clone(&self.val),
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Oi16 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(
                f,
                "Oi16 status val",
                &self.status,
                &&self.val,
            )
        }
    }
    impl Ei16 {
        fn _magic() -> i16 {
            let a = ();
            &a as *const () as i16
        }
        fn magic() -> i16 {
            use std::sync::atomic::Ordering::Relaxed;
            let c = MAGIC.load(Relaxed);
            let next = c.wrapping_mul(c.wrapping_add(1)).wrapping_mul(6).wrapping_add(1);
            let next = if next == c { Self::_magic() as usize } else { next };
            MAGIC.store(next, Relaxed);
            c as i16
        }
        #[inline(always)]
        fn new_basic(val: i16) -> Self {
            let m = Self::magic().wrapping_mul(val);
            Self::SS(m, val ^ m)
        }
        #[inline(always)]
        fn new_sc(val: i16, c2: Oi16) -> Self {
            Self::SC(val ^ c2.value(), c2)
        }
        #[inline(always)]
        fn new_cs(mut val: i16, c1: Oi16) -> Self {
            val ^= c1.value();
            Self::CS(c1, val)
        }
        #[inline(always)]
        fn new_cc(c1: Oi16, c2: Oi16) -> Self {
            Self::CC(c1, c2)
        }
        #[inline(always)]
        fn value(&self) -> i16 {
            match self {
                Self::SS(a, b) => a ^ b,
                Self::SC(a, b) => a ^ b.value(),
                Self::CS(a, b) => a.value() ^ b,
                Self::CC(a, b) => a.value() ^ b.value(),
            }
        }
    }
    impl Oi16 {
        pub const MAGIC: i16 = (7895123i128 | (7895123i128 << 60)) as i16;
        #[inline(always)]
        pub fn new_basic(val: i16) -> Self {
            let m = Ei16::magic() ^ val;
            Self {
                status: m ^ val,
                val: Box::new(Ei16::new_basic(val)),
            }
        }
        #[inline(always)]
        pub fn new_cs(val: i16, c1: Self) -> Self {
            let m = Ei16::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Ei16::new_cs(val, c1)),
            }
        }
        #[inline(always)]
        pub fn new_sc(val: i16, c2: Self) -> Self {
            let m = Ei16::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Ei16::new_sc(val, c2)),
            }
        }
        #[inline(always)]
        pub fn new(val: i16) -> Self {
            let m = Ei16::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Ei16::new_cc(Self::new_basic(val ^ m), Self::new_basic(m))),
            }
        }
        #[inline(always)]
        pub fn new_cssc(val: i16) -> Self {
            let m = Ei16::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(
                    Ei16::new_cc(
                        Self::new_cs(val ^ m, Self::new_basic(m ^ val ^ Self::MAGIC)),
                        Self::new_sc(m, Self::new_basic(val ^ Self::MAGIC)),
                    ),
                ),
            }
        }
        #[inline(always)]
        pub fn from_raw(tuple: (i16, Ei16)) -> Self {
            Self {
                status: tuple.0,
                val: Box::new(tuple.1),
            }
        }
        #[inline(always)]
        pub fn into_raw(self) -> (i16, Ei16) {
            (self.status, *self.val)
        }
        #[inline(always)]
        pub fn value(&self) -> i16 {
            self.val.value()
        }
        pub fn assign(&mut self, mut val: i16) {
            if self.status & 31 == 0 {
                let tmp = 3511 as i16 + self.value().wrapping_mul(Self::MAGIC);
                self.status += tmp & (-32i128) as i16;
                val ^= self.value() ^ tmp;
                match *self.val {
                    Ei16::SS(ref mut a, ref mut b) => {
                        *a ^= val;
                        *b ^= tmp;
                    }
                    Ei16::SC(ref mut a, ref mut b) | Ei16::CS(ref mut b, ref mut a) => {
                        *a ^= val;
                        b.assign(tmp ^ b.value())
                    }
                    Ei16::CC(ref mut a, ref mut b) => {
                        a.assign(val ^ a.value());
                        b.assign(tmp ^ b.value())
                    }
                }
            } else {
                val ^= self.value();
                if self.status & 32 == 0 {
                    match *self.val {
                        Ei16::SS(ref mut a, _) | Ei16::SC(ref mut a, _) => *a ^= val,
                        Ei16::CS(ref mut a, _) | Ei16::CC(ref mut a, _) => {
                            a.assign(val ^ a.value())
                        }
                    }
                } else {
                    match *self.val {
                        Ei16::SS(_, ref mut a) | Ei16::CS(_, ref mut a) => *a ^= val,
                        Ei16::SC(_, ref mut a) | Ei16::CC(_, ref mut a) => {
                            a.assign(val ^ a.value())
                        }
                    }
                }
            }
            self.status += Self::MAGIC;
        }
    }
    impl std::fmt::Display for Oi16 {
        #[inline(always)]
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
            self.value().fmt(f)
        }
    }
    impl CustomAssign<i16> for Oi16 {
        #[inline(always)]
        fn custom_assign(&mut self, rhs: i16) {
            self.assign(rhs);
        }
    }
    impl CustomInitialize<i16> for Oi16 {
        #[inline(always)]
        fn custom_initialize(rhs: i16) -> Self {
            Self::new(rhs)
        }
    }
    default impl<T: Into<i16>> CustomAssign<T> for Oi16 {
        #[inline(always)]
        default fn custom_assign(&mut self, rhs: T) {
            self.assign(rhs.into());
        }
    }
    default impl<T: Into<i16>> CustomInitialize<T> for Oi16 {
        #[inline(always)]
        default fn custom_initialize(rhs: T) -> Self {
            Self::new(rhs.into())
        }
    }
    impl<T> AddAssign<T> for Oi16
    where
        i16: Add<T, Output = i16>,
    {
        #[inline(always)]
        fn add_assign(&mut self, rhs: T) {
            self.assign(self.value().add(rhs))
        }
    }
    impl AddAssign for Oi16 {
        #[inline(always)]
        fn add_assign(&mut self, rhs: Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl AddAssign<&Oi16> for Oi16 {
        #[inline(always)]
        fn add_assign(&mut self, rhs: &Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl Add<Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn add(self, rhs: Oi16) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn add(self, rhs: Oi16) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn add(self, rhs: Oi16) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn add(self, rhs: &Oi16) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn add(self, rhs: &Oi16) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn add(self, rhs: &Oi16) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn add(self, rhs: &mut Oi16) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn add(self, rhs: &mut Oi16) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn add(self, rhs: &mut Oi16) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn add(self, rhs: i16) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn add(self, rhs: i16) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn add(self, rhs: i16) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<&i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn add(self, rhs: &i16) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn add(self, rhs: &i16) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn add(self, rhs: &i16) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn add(self, rhs: &mut i16) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn add(self, rhs: &mut i16) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn add(self, rhs: &mut i16) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl<T> SubAssign<T> for Oi16
    where
        i16: Sub<T, Output = i16>,
    {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: T) {
            self.assign(self.value().sub(rhs))
        }
    }
    impl SubAssign for Oi16 {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl SubAssign<&Oi16> for Oi16 {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: &Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl Sub<Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn sub(self, rhs: Oi16) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn sub(self, rhs: Oi16) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn sub(self, rhs: Oi16) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn sub(self, rhs: &Oi16) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn sub(self, rhs: &Oi16) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn sub(self, rhs: &Oi16) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn sub(self, rhs: &mut Oi16) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn sub(self, rhs: &mut Oi16) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn sub(self, rhs: &mut Oi16) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn sub(self, rhs: i16) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn sub(self, rhs: i16) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn sub(self, rhs: i16) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<&i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn sub(self, rhs: &i16) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn sub(self, rhs: &i16) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn sub(self, rhs: &i16) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn sub(self, rhs: &mut i16) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn sub(self, rhs: &mut i16) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn sub(self, rhs: &mut i16) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl<T> MulAssign<T> for Oi16
    where
        i16: Mul<T, Output = i16>,
    {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: T) {
            self.assign(self.value().mul(rhs))
        }
    }
    impl MulAssign for Oi16 {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl MulAssign<&Oi16> for Oi16 {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: &Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl Mul<Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn mul(self, rhs: Oi16) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn mul(self, rhs: Oi16) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn mul(self, rhs: Oi16) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn mul(self, rhs: &Oi16) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn mul(self, rhs: &Oi16) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn mul(self, rhs: &Oi16) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn mul(self, rhs: &mut Oi16) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn mul(self, rhs: &mut Oi16) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn mul(self, rhs: &mut Oi16) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn mul(self, rhs: i16) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn mul(self, rhs: i16) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn mul(self, rhs: i16) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<&i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn mul(self, rhs: &i16) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn mul(self, rhs: &i16) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn mul(self, rhs: &i16) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn mul(self, rhs: &mut i16) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn mul(self, rhs: &mut i16) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn mul(self, rhs: &mut i16) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl<T> DivAssign<T> for Oi16
    where
        i16: Div<T, Output = i16>,
    {
        #[inline(always)]
        fn div_assign(&mut self, rhs: T) {
            self.assign(self.value().div(rhs))
        }
    }
    impl DivAssign for Oi16 {
        #[inline(always)]
        fn div_assign(&mut self, rhs: Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl DivAssign<&Oi16> for Oi16 {
        #[inline(always)]
        fn div_assign(&mut self, rhs: &Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl Div<Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn div(self, rhs: Oi16) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn div(self, rhs: Oi16) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn div(self, rhs: Oi16) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn div(self, rhs: &Oi16) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn div(self, rhs: &Oi16) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn div(self, rhs: &Oi16) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn div(self, rhs: &mut Oi16) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn div(self, rhs: &mut Oi16) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn div(self, rhs: &mut Oi16) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn div(self, rhs: i16) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn div(self, rhs: i16) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn div(self, rhs: i16) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<&i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn div(self, rhs: &i16) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn div(self, rhs: &i16) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn div(self, rhs: &i16) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn div(self, rhs: &mut i16) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn div(self, rhs: &mut i16) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn div(self, rhs: &mut i16) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl<T> RemAssign<T> for Oi16
    where
        i16: Rem<T, Output = i16>,
    {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: T) {
            self.assign(self.value().rem(rhs))
        }
    }
    impl RemAssign for Oi16 {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl RemAssign<&Oi16> for Oi16 {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: &Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl Rem<Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn rem(self, rhs: Oi16) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn rem(self, rhs: Oi16) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn rem(self, rhs: Oi16) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn rem(self, rhs: &Oi16) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn rem(self, rhs: &Oi16) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn rem(self, rhs: &Oi16) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn rem(self, rhs: &mut Oi16) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn rem(self, rhs: &mut Oi16) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn rem(self, rhs: &mut Oi16) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn rem(self, rhs: i16) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn rem(self, rhs: i16) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn rem(self, rhs: i16) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<&i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn rem(self, rhs: &i16) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn rem(self, rhs: &i16) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn rem(self, rhs: &i16) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn rem(self, rhs: &mut i16) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn rem(self, rhs: &mut i16) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn rem(self, rhs: &mut i16) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl<T> ShlAssign<T> for Oi16
    where
        i16: Shl<T, Output = i16>,
    {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: T) {
            self.assign(self.value().shl(rhs))
        }
    }
    impl ShlAssign for Oi16 {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl ShlAssign<&Oi16> for Oi16 {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl Shl<Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shl(self, rhs: Oi16) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shl(self, rhs: Oi16) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shl(self, rhs: Oi16) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shl(self, rhs: &Oi16) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shl(self, rhs: &Oi16) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shl(self, rhs: &Oi16) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shl(self, rhs: &mut Oi16) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shl(self, rhs: &mut Oi16) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shl(self, rhs: &mut Oi16) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shl(self, rhs: i16) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shl(self, rhs: i16) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shl(self, rhs: i16) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<&i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shl(self, rhs: &i16) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shl(self, rhs: &i16) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shl(self, rhs: &i16) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shl(self, rhs: &mut i16) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shl(self, rhs: &mut i16) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shl(self, rhs: &mut i16) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl<T> ShrAssign<T> for Oi16
    where
        i16: Shr<T, Output = i16>,
    {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: T) {
            self.assign(self.value().shr(rhs))
        }
    }
    impl ShrAssign for Oi16 {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl ShrAssign<&Oi16> for Oi16 {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl Shr<Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shr(self, rhs: Oi16) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shr(self, rhs: Oi16) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shr(self, rhs: Oi16) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shr(self, rhs: &Oi16) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shr(self, rhs: &Oi16) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shr(self, rhs: &Oi16) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shr(self, rhs: &mut Oi16) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shr(self, rhs: &mut Oi16) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shr(self, rhs: &mut Oi16) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shr(self, rhs: i16) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shr(self, rhs: i16) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shr(self, rhs: i16) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<&i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shr(self, rhs: &i16) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shr(self, rhs: &i16) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shr(self, rhs: &i16) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shr(self, rhs: &mut i16) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shr(self, rhs: &mut i16) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn shr(self, rhs: &mut i16) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl<T> BitAndAssign<T> for Oi16
    where
        i16: BitAnd<T, Output = i16>,
    {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: T) {
            self.assign(self.value().bitand(rhs))
        }
    }
    impl BitAndAssign for Oi16 {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAndAssign<&Oi16> for Oi16 {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAnd<Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitand(self, rhs: Oi16) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitand(self, rhs: Oi16) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitand(self, rhs: Oi16) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitand(self, rhs: &Oi16) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitand(self, rhs: &Oi16) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitand(self, rhs: &Oi16) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitand(self, rhs: &mut Oi16) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitand(self, rhs: &mut Oi16) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitand(self, rhs: &mut Oi16) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitand(self, rhs: i16) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitand(self, rhs: i16) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitand(self, rhs: i16) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<&i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitand(self, rhs: &i16) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitand(self, rhs: &i16) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitand(self, rhs: &i16) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitand(self, rhs: &mut i16) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitand(self, rhs: &mut i16) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitand(self, rhs: &mut i16) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl<T> BitOrAssign<T> for Oi16
    where
        i16: BitOr<T, Output = i16>,
    {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitor(rhs))
        }
    }
    impl BitOrAssign for Oi16 {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOrAssign<&Oi16> for Oi16 {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOr<Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitor(self, rhs: Oi16) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitor(self, rhs: Oi16) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitor(self, rhs: Oi16) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitor(self, rhs: &Oi16) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitor(self, rhs: &Oi16) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitor(self, rhs: &Oi16) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitor(self, rhs: &mut Oi16) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitor(self, rhs: &mut Oi16) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitor(self, rhs: &mut Oi16) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitor(self, rhs: i16) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitor(self, rhs: i16) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitor(self, rhs: i16) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<&i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitor(self, rhs: &i16) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitor(self, rhs: &i16) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitor(self, rhs: &i16) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitor(self, rhs: &mut i16) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitor(self, rhs: &mut i16) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitor(self, rhs: &mut i16) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl<T> BitXorAssign<T> for Oi16
    where
        i16: BitXor<T, Output = i16>,
    {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitxor(rhs))
        }
    }
    impl BitXorAssign for Oi16 {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXorAssign<&Oi16> for Oi16 {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXor<Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitxor(self, rhs: Oi16) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitxor(self, rhs: Oi16) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitxor(self, rhs: Oi16) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitxor(self, rhs: &Oi16) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitxor(self, rhs: &Oi16) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitxor(self, rhs: &Oi16) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Oi16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Oi16) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Oi16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Oi16) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Oi16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Oi16) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitxor(self, rhs: i16) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitxor(self, rhs: i16) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitxor(self, rhs: i16) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<&i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitxor(self, rhs: &i16) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitxor(self, rhs: &i16) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitxor(self, rhs: &i16) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut i16> for Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitxor(self, rhs: &mut i16) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut i16> for &Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitxor(self, rhs: &mut i16) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut i16> for &mut Oi16 {
        type Output = i16;
        #[inline(always)]
        fn bitxor(self, rhs: &mut i16) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl std::cmp::PartialEq for Oi16 {
        fn eq(&self, rhs: &Self) -> bool {
            self.value() == rhs.value()
        }
        fn ne(&self, rhs: &Self) -> bool {
            self.value() != rhs.value()
        }
    }
    impl std::cmp::Eq for Oi16 {}
    impl std::cmp::PartialEq<i16> for Oi16 {
        fn eq(&self, rhs: &i16) -> bool {
            self.value() == *rhs
        }
    }
    impl std::cmp::PartialEq<Oi16> for i16 {
        fn eq(&self, rhs: &Oi16) -> bool {
            *self == rhs.value()
        }
    }
    impl std::cmp::PartialOrd for Oi16 {
        fn partial_cmp(&self, rhs: &Self) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Self) -> bool {
            self.value() < rhs.value()
        }
        fn le(&self, rhs: &Self) -> bool {
            self.value() <= rhs.value()
        }
        fn gt(&self, rhs: &Self) -> bool {
            self.value() > rhs.value()
        }
        fn ge(&self, rhs: &Self) -> bool {
            self.value() >= rhs.value()
        }
    }
    impl std::cmp::PartialOrd<i16> for Oi16 {
        fn partial_cmp(&self, rhs: &i16) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(rhs)
        }
        fn lt(&self, rhs: &i16) -> bool {
            self.value() < *rhs
        }
        fn le(&self, rhs: &i16) -> bool {
            self.value() <= *rhs
        }
        fn gt(&self, rhs: &i16) -> bool {
            self.value() > *rhs
        }
        fn ge(&self, rhs: &i16) -> bool {
            self.value() >= *rhs
        }
    }
    impl std::cmp::PartialOrd<Oi16> for i16 {
        fn partial_cmp(&self, rhs: &Oi16) -> Option<std::cmp::Ordering> {
            self.partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Oi16) -> bool {
            *self < rhs.value()
        }
        fn le(&self, rhs: &Oi16) -> bool {
            *self <= rhs.value()
        }
        fn gt(&self, rhs: &Oi16) -> bool {
            *self > rhs.value()
        }
        fn ge(&self, rhs: &Oi16) -> bool {
            *self >= rhs.value()
        }
    }
    impl std::cmp::Ord for Oi16 {
        fn cmp(&self, rhs: &Self) -> std::cmp::Ordering {
            self.value().cmp(&rhs.value())
        }
    }
}
pub use oei16::{Oi16, Ei16};
pub mod oei32 {
    use std::ops::*;
    use crate::custom_ops::{CustomInitialize, CustomAssign};
    static MAGIC: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(
        (7895123i128 | (7895123i128 << 60)) as usize,
    );
    ///Ei32 is the basic storage unit of Oi32
    /// it would prevent Cheat Engine from figure out what is changed, thus stop Cheat Engine
    /// modify the value.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub enum Ei32 {
        SS(i32, i32),
        SC(i32, Oi32),
        CS(Oi32, i32),
        CC(Oi32, Oi32),
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Ei32 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            match self {
                Self::SS(__self_0, __self_1) => {
                    Ei32::SS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    Ei32::SC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    Ei32::CS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    Ei32::CC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Ei32 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            match self {
                Self::SS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SC",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CC",
                        __self_0,
                        &__self_1,
                    )
                }
            }
        }
    }
    ///Oi32 is the obfuscate version of i32
    /// it acts quite like the original primitive type, but will prevent most Cheat Engine user
    /// from modifying it unless they are very familar with both Rust program and your code.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub struct Oi32 {
        pub status: i32,
        pub val: Box<Ei32>,
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Oi32 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            Oi32 {
                status: ::core::clone::Clone::clone(&self.status),
                val: ::core::clone::Clone::clone(&self.val),
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Oi32 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(
                f,
                "Oi32 status val",
                &self.status,
                &&self.val,
            )
        }
    }
    impl Ei32 {
        fn _magic() -> i32 {
            let a = ();
            &a as *const () as i32
        }
        fn magic() -> i32 {
            use std::sync::atomic::Ordering::Relaxed;
            let c = MAGIC.load(Relaxed);
            let next = c.wrapping_mul(c.wrapping_add(1)).wrapping_mul(6).wrapping_add(1);
            let next = if next == c { Self::_magic() as usize } else { next };
            MAGIC.store(next, Relaxed);
            c as i32
        }
        #[inline(always)]
        fn new_basic(val: i32) -> Self {
            let m = Self::magic().wrapping_mul(val);
            Self::SS(m, val ^ m)
        }
        #[inline(always)]
        fn new_sc(val: i32, c2: Oi32) -> Self {
            Self::SC(val ^ c2.value(), c2)
        }
        #[inline(always)]
        fn new_cs(mut val: i32, c1: Oi32) -> Self {
            val ^= c1.value();
            Self::CS(c1, val)
        }
        #[inline(always)]
        fn new_cc(c1: Oi32, c2: Oi32) -> Self {
            Self::CC(c1, c2)
        }
        #[inline(always)]
        fn value(&self) -> i32 {
            match self {
                Self::SS(a, b) => a ^ b,
                Self::SC(a, b) => a ^ b.value(),
                Self::CS(a, b) => a.value() ^ b,
                Self::CC(a, b) => a.value() ^ b.value(),
            }
        }
    }
    impl Oi32 {
        pub const MAGIC: i32 = (7895123i128 | (7895123i128 << 60)) as i32;
        #[inline(always)]
        pub fn new_basic(val: i32) -> Self {
            let m = Ei32::magic() ^ val;
            Self {
                status: m ^ val,
                val: Box::new(Ei32::new_basic(val)),
            }
        }
        #[inline(always)]
        pub fn new_cs(val: i32, c1: Self) -> Self {
            let m = Ei32::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Ei32::new_cs(val, c1)),
            }
        }
        #[inline(always)]
        pub fn new_sc(val: i32, c2: Self) -> Self {
            let m = Ei32::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Ei32::new_sc(val, c2)),
            }
        }
        #[inline(always)]
        pub fn new(val: i32) -> Self {
            let m = Ei32::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Ei32::new_cc(Self::new_basic(val ^ m), Self::new_basic(m))),
            }
        }
        #[inline(always)]
        pub fn new_cssc(val: i32) -> Self {
            let m = Ei32::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(
                    Ei32::new_cc(
                        Self::new_cs(val ^ m, Self::new_basic(m ^ val ^ Self::MAGIC)),
                        Self::new_sc(m, Self::new_basic(val ^ Self::MAGIC)),
                    ),
                ),
            }
        }
        #[inline(always)]
        pub fn from_raw(tuple: (i32, Ei32)) -> Self {
            Self {
                status: tuple.0,
                val: Box::new(tuple.1),
            }
        }
        #[inline(always)]
        pub fn into_raw(self) -> (i32, Ei32) {
            (self.status, *self.val)
        }
        #[inline(always)]
        pub fn value(&self) -> i32 {
            self.val.value()
        }
        pub fn assign(&mut self, mut val: i32) {
            if self.status & 31 == 0 {
                let tmp = 3511 as i32 + self.value().wrapping_mul(Self::MAGIC);
                self.status += tmp & (-32i128) as i32;
                val ^= self.value() ^ tmp;
                match *self.val {
                    Ei32::SS(ref mut a, ref mut b) => {
                        *a ^= val;
                        *b ^= tmp;
                    }
                    Ei32::SC(ref mut a, ref mut b) | Ei32::CS(ref mut b, ref mut a) => {
                        *a ^= val;
                        b.assign(tmp ^ b.value())
                    }
                    Ei32::CC(ref mut a, ref mut b) => {
                        a.assign(val ^ a.value());
                        b.assign(tmp ^ b.value())
                    }
                }
            } else {
                val ^= self.value();
                if self.status & 32 == 0 {
                    match *self.val {
                        Ei32::SS(ref mut a, _) | Ei32::SC(ref mut a, _) => *a ^= val,
                        Ei32::CS(ref mut a, _) | Ei32::CC(ref mut a, _) => {
                            a.assign(val ^ a.value())
                        }
                    }
                } else {
                    match *self.val {
                        Ei32::SS(_, ref mut a) | Ei32::CS(_, ref mut a) => *a ^= val,
                        Ei32::SC(_, ref mut a) | Ei32::CC(_, ref mut a) => {
                            a.assign(val ^ a.value())
                        }
                    }
                }
            }
            self.status += Self::MAGIC;
        }
    }
    impl std::fmt::Display for Oi32 {
        #[inline(always)]
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
            self.value().fmt(f)
        }
    }
    impl CustomAssign<i32> for Oi32 {
        #[inline(always)]
        fn custom_assign(&mut self, rhs: i32) {
            self.assign(rhs);
        }
    }
    impl CustomInitialize<i32> for Oi32 {
        #[inline(always)]
        fn custom_initialize(rhs: i32) -> Self {
            Self::new(rhs)
        }
    }
    default impl<T: Into<i32>> CustomAssign<T> for Oi32 {
        #[inline(always)]
        default fn custom_assign(&mut self, rhs: T) {
            self.assign(rhs.into());
        }
    }
    default impl<T: Into<i32>> CustomInitialize<T> for Oi32 {
        #[inline(always)]
        default fn custom_initialize(rhs: T) -> Self {
            Self::new(rhs.into())
        }
    }
    impl<T> AddAssign<T> for Oi32
    where
        i32: Add<T, Output = i32>,
    {
        #[inline(always)]
        fn add_assign(&mut self, rhs: T) {
            self.assign(self.value().add(rhs))
        }
    }
    impl AddAssign for Oi32 {
        #[inline(always)]
        fn add_assign(&mut self, rhs: Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl AddAssign<&Oi32> for Oi32 {
        #[inline(always)]
        fn add_assign(&mut self, rhs: &Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl Add<Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn add(self, rhs: Oi32) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn add(self, rhs: Oi32) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn add(self, rhs: Oi32) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn add(self, rhs: &Oi32) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn add(self, rhs: &Oi32) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn add(self, rhs: &Oi32) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn add(self, rhs: &mut Oi32) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn add(self, rhs: &mut Oi32) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn add(self, rhs: &mut Oi32) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn add(self, rhs: i32) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn add(self, rhs: i32) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn add(self, rhs: i32) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<&i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn add(self, rhs: &i32) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn add(self, rhs: &i32) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn add(self, rhs: &i32) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn add(self, rhs: &mut i32) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn add(self, rhs: &mut i32) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn add(self, rhs: &mut i32) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl<T> SubAssign<T> for Oi32
    where
        i32: Sub<T, Output = i32>,
    {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: T) {
            self.assign(self.value().sub(rhs))
        }
    }
    impl SubAssign for Oi32 {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl SubAssign<&Oi32> for Oi32 {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: &Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl Sub<Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn sub(self, rhs: Oi32) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn sub(self, rhs: Oi32) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn sub(self, rhs: Oi32) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn sub(self, rhs: &Oi32) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn sub(self, rhs: &Oi32) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn sub(self, rhs: &Oi32) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn sub(self, rhs: &mut Oi32) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn sub(self, rhs: &mut Oi32) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn sub(self, rhs: &mut Oi32) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn sub(self, rhs: i32) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn sub(self, rhs: i32) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn sub(self, rhs: i32) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<&i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn sub(self, rhs: &i32) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn sub(self, rhs: &i32) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn sub(self, rhs: &i32) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn sub(self, rhs: &mut i32) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn sub(self, rhs: &mut i32) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn sub(self, rhs: &mut i32) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl<T> MulAssign<T> for Oi32
    where
        i32: Mul<T, Output = i32>,
    {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: T) {
            self.assign(self.value().mul(rhs))
        }
    }
    impl MulAssign for Oi32 {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl MulAssign<&Oi32> for Oi32 {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: &Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl Mul<Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn mul(self, rhs: Oi32) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn mul(self, rhs: Oi32) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn mul(self, rhs: Oi32) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn mul(self, rhs: &Oi32) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn mul(self, rhs: &Oi32) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn mul(self, rhs: &Oi32) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn mul(self, rhs: &mut Oi32) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn mul(self, rhs: &mut Oi32) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn mul(self, rhs: &mut Oi32) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn mul(self, rhs: i32) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn mul(self, rhs: i32) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn mul(self, rhs: i32) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<&i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn mul(self, rhs: &i32) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn mul(self, rhs: &i32) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn mul(self, rhs: &i32) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn mul(self, rhs: &mut i32) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn mul(self, rhs: &mut i32) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn mul(self, rhs: &mut i32) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl<T> DivAssign<T> for Oi32
    where
        i32: Div<T, Output = i32>,
    {
        #[inline(always)]
        fn div_assign(&mut self, rhs: T) {
            self.assign(self.value().div(rhs))
        }
    }
    impl DivAssign for Oi32 {
        #[inline(always)]
        fn div_assign(&mut self, rhs: Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl DivAssign<&Oi32> for Oi32 {
        #[inline(always)]
        fn div_assign(&mut self, rhs: &Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl Div<Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn div(self, rhs: Oi32) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn div(self, rhs: Oi32) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn div(self, rhs: Oi32) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn div(self, rhs: &Oi32) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn div(self, rhs: &Oi32) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn div(self, rhs: &Oi32) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn div(self, rhs: &mut Oi32) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn div(self, rhs: &mut Oi32) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn div(self, rhs: &mut Oi32) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn div(self, rhs: i32) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn div(self, rhs: i32) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn div(self, rhs: i32) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<&i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn div(self, rhs: &i32) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn div(self, rhs: &i32) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn div(self, rhs: &i32) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn div(self, rhs: &mut i32) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn div(self, rhs: &mut i32) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn div(self, rhs: &mut i32) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl<T> RemAssign<T> for Oi32
    where
        i32: Rem<T, Output = i32>,
    {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: T) {
            self.assign(self.value().rem(rhs))
        }
    }
    impl RemAssign for Oi32 {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl RemAssign<&Oi32> for Oi32 {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: &Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl Rem<Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn rem(self, rhs: Oi32) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn rem(self, rhs: Oi32) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn rem(self, rhs: Oi32) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn rem(self, rhs: &Oi32) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn rem(self, rhs: &Oi32) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn rem(self, rhs: &Oi32) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn rem(self, rhs: &mut Oi32) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn rem(self, rhs: &mut Oi32) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn rem(self, rhs: &mut Oi32) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn rem(self, rhs: i32) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn rem(self, rhs: i32) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn rem(self, rhs: i32) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<&i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn rem(self, rhs: &i32) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn rem(self, rhs: &i32) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn rem(self, rhs: &i32) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn rem(self, rhs: &mut i32) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn rem(self, rhs: &mut i32) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn rem(self, rhs: &mut i32) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl<T> ShlAssign<T> for Oi32
    where
        i32: Shl<T, Output = i32>,
    {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: T) {
            self.assign(self.value().shl(rhs))
        }
    }
    impl ShlAssign for Oi32 {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl ShlAssign<&Oi32> for Oi32 {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl Shl<Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shl(self, rhs: Oi32) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shl(self, rhs: Oi32) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shl(self, rhs: Oi32) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shl(self, rhs: &Oi32) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shl(self, rhs: &Oi32) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shl(self, rhs: &Oi32) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shl(self, rhs: &mut Oi32) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shl(self, rhs: &mut Oi32) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shl(self, rhs: &mut Oi32) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shl(self, rhs: i32) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shl(self, rhs: i32) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shl(self, rhs: i32) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<&i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shl(self, rhs: &i32) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shl(self, rhs: &i32) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shl(self, rhs: &i32) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shl(self, rhs: &mut i32) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shl(self, rhs: &mut i32) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shl(self, rhs: &mut i32) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl<T> ShrAssign<T> for Oi32
    where
        i32: Shr<T, Output = i32>,
    {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: T) {
            self.assign(self.value().shr(rhs))
        }
    }
    impl ShrAssign for Oi32 {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl ShrAssign<&Oi32> for Oi32 {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl Shr<Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shr(self, rhs: Oi32) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shr(self, rhs: Oi32) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shr(self, rhs: Oi32) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shr(self, rhs: &Oi32) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shr(self, rhs: &Oi32) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shr(self, rhs: &Oi32) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shr(self, rhs: &mut Oi32) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shr(self, rhs: &mut Oi32) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shr(self, rhs: &mut Oi32) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shr(self, rhs: i32) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shr(self, rhs: i32) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shr(self, rhs: i32) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<&i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shr(self, rhs: &i32) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shr(self, rhs: &i32) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shr(self, rhs: &i32) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shr(self, rhs: &mut i32) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shr(self, rhs: &mut i32) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn shr(self, rhs: &mut i32) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl<T> BitAndAssign<T> for Oi32
    where
        i32: BitAnd<T, Output = i32>,
    {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: T) {
            self.assign(self.value().bitand(rhs))
        }
    }
    impl BitAndAssign for Oi32 {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAndAssign<&Oi32> for Oi32 {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAnd<Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitand(self, rhs: Oi32) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitand(self, rhs: Oi32) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitand(self, rhs: Oi32) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitand(self, rhs: &Oi32) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitand(self, rhs: &Oi32) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitand(self, rhs: &Oi32) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitand(self, rhs: &mut Oi32) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitand(self, rhs: &mut Oi32) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitand(self, rhs: &mut Oi32) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitand(self, rhs: i32) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitand(self, rhs: i32) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitand(self, rhs: i32) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<&i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitand(self, rhs: &i32) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitand(self, rhs: &i32) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitand(self, rhs: &i32) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitand(self, rhs: &mut i32) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitand(self, rhs: &mut i32) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitand(self, rhs: &mut i32) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl<T> BitOrAssign<T> for Oi32
    where
        i32: BitOr<T, Output = i32>,
    {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitor(rhs))
        }
    }
    impl BitOrAssign for Oi32 {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOrAssign<&Oi32> for Oi32 {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOr<Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitor(self, rhs: Oi32) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitor(self, rhs: Oi32) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitor(self, rhs: Oi32) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitor(self, rhs: &Oi32) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitor(self, rhs: &Oi32) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitor(self, rhs: &Oi32) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitor(self, rhs: &mut Oi32) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitor(self, rhs: &mut Oi32) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitor(self, rhs: &mut Oi32) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitor(self, rhs: i32) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitor(self, rhs: i32) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitor(self, rhs: i32) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<&i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitor(self, rhs: &i32) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitor(self, rhs: &i32) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitor(self, rhs: &i32) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitor(self, rhs: &mut i32) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitor(self, rhs: &mut i32) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitor(self, rhs: &mut i32) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl<T> BitXorAssign<T> for Oi32
    where
        i32: BitXor<T, Output = i32>,
    {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitxor(rhs))
        }
    }
    impl BitXorAssign for Oi32 {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXorAssign<&Oi32> for Oi32 {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXor<Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitxor(self, rhs: Oi32) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitxor(self, rhs: Oi32) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitxor(self, rhs: Oi32) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitxor(self, rhs: &Oi32) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitxor(self, rhs: &Oi32) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitxor(self, rhs: &Oi32) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Oi32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Oi32) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Oi32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Oi32) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Oi32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Oi32) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitxor(self, rhs: i32) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitxor(self, rhs: i32) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitxor(self, rhs: i32) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<&i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitxor(self, rhs: &i32) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitxor(self, rhs: &i32) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitxor(self, rhs: &i32) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut i32> for Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitxor(self, rhs: &mut i32) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut i32> for &Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitxor(self, rhs: &mut i32) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut i32> for &mut Oi32 {
        type Output = i32;
        #[inline(always)]
        fn bitxor(self, rhs: &mut i32) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl std::cmp::PartialEq for Oi32 {
        fn eq(&self, rhs: &Self) -> bool {
            self.value() == rhs.value()
        }
        fn ne(&self, rhs: &Self) -> bool {
            self.value() != rhs.value()
        }
    }
    impl std::cmp::Eq for Oi32 {}
    impl std::cmp::PartialEq<i32> for Oi32 {
        fn eq(&self, rhs: &i32) -> bool {
            self.value() == *rhs
        }
    }
    impl std::cmp::PartialEq<Oi32> for i32 {
        fn eq(&self, rhs: &Oi32) -> bool {
            *self == rhs.value()
        }
    }
    impl std::cmp::PartialOrd for Oi32 {
        fn partial_cmp(&self, rhs: &Self) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Self) -> bool {
            self.value() < rhs.value()
        }
        fn le(&self, rhs: &Self) -> bool {
            self.value() <= rhs.value()
        }
        fn gt(&self, rhs: &Self) -> bool {
            self.value() > rhs.value()
        }
        fn ge(&self, rhs: &Self) -> bool {
            self.value() >= rhs.value()
        }
    }
    impl std::cmp::PartialOrd<i32> for Oi32 {
        fn partial_cmp(&self, rhs: &i32) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(rhs)
        }
        fn lt(&self, rhs: &i32) -> bool {
            self.value() < *rhs
        }
        fn le(&self, rhs: &i32) -> bool {
            self.value() <= *rhs
        }
        fn gt(&self, rhs: &i32) -> bool {
            self.value() > *rhs
        }
        fn ge(&self, rhs: &i32) -> bool {
            self.value() >= *rhs
        }
    }
    impl std::cmp::PartialOrd<Oi32> for i32 {
        fn partial_cmp(&self, rhs: &Oi32) -> Option<std::cmp::Ordering> {
            self.partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Oi32) -> bool {
            *self < rhs.value()
        }
        fn le(&self, rhs: &Oi32) -> bool {
            *self <= rhs.value()
        }
        fn gt(&self, rhs: &Oi32) -> bool {
            *self > rhs.value()
        }
        fn ge(&self, rhs: &Oi32) -> bool {
            *self >= rhs.value()
        }
    }
    impl std::cmp::Ord for Oi32 {
        fn cmp(&self, rhs: &Self) -> std::cmp::Ordering {
            self.value().cmp(&rhs.value())
        }
    }
}
pub use oei32::{Oi32, Ei32};
pub mod oei64 {
    use std::ops::*;
    use crate::custom_ops::{CustomInitialize, CustomAssign};
    static MAGIC: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(
        (7895123i128 | (7895123i128 << 60)) as usize,
    );
    ///Ei64 is the basic storage unit of Oi64
    /// it would prevent Cheat Engine from figure out what is changed, thus stop Cheat Engine
    /// modify the value.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub enum Ei64 {
        SS(i64, i64),
        SC(i64, Oi64),
        CS(Oi64, i64),
        CC(Oi64, Oi64),
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Ei64 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            match self {
                Self::SS(__self_0, __self_1) => {
                    Ei64::SS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    Ei64::SC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    Ei64::CS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    Ei64::CC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Ei64 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            match self {
                Self::SS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SC",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CC",
                        __self_0,
                        &__self_1,
                    )
                }
            }
        }
    }
    ///Oi64 is the obfuscate version of i64
    /// it acts quite like the original primitive type, but will prevent most Cheat Engine user
    /// from modifying it unless they are very familar with both Rust program and your code.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub struct Oi64 {
        pub status: i64,
        pub val: Box<Ei64>,
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Oi64 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            Oi64 {
                status: ::core::clone::Clone::clone(&self.status),
                val: ::core::clone::Clone::clone(&self.val),
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Oi64 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(
                f,
                "Oi64 status val",
                &self.status,
                &&self.val,
            )
        }
    }
    impl Ei64 {
        fn _magic() -> i64 {
            let a = ();
            &a as *const () as i64
        }
        fn magic() -> i64 {
            use std::sync::atomic::Ordering::Relaxed;
            let c = MAGIC.load(Relaxed);
            let next = c.wrapping_mul(c.wrapping_add(1)).wrapping_mul(6).wrapping_add(1);
            let next = if next == c { Self::_magic() as usize } else { next };
            MAGIC.store(next, Relaxed);
            c as i64
        }
        #[inline(always)]
        fn new_basic(val: i64) -> Self {
            let m = Self::magic().wrapping_mul(val);
            Self::SS(m, val ^ m)
        }
        #[inline(always)]
        fn new_sc(val: i64, c2: Oi64) -> Self {
            Self::SC(val ^ c2.value(), c2)
        }
        #[inline(always)]
        fn new_cs(mut val: i64, c1: Oi64) -> Self {
            val ^= c1.value();
            Self::CS(c1, val)
        }
        #[inline(always)]
        fn new_cc(c1: Oi64, c2: Oi64) -> Self {
            Self::CC(c1, c2)
        }
        #[inline(always)]
        fn value(&self) -> i64 {
            match self {
                Self::SS(a, b) => a ^ b,
                Self::SC(a, b) => a ^ b.value(),
                Self::CS(a, b) => a.value() ^ b,
                Self::CC(a, b) => a.value() ^ b.value(),
            }
        }
    }
    impl Oi64 {
        pub const MAGIC: i64 = (7895123i128 | (7895123i128 << 60)) as i64;
        #[inline(always)]
        pub fn new_basic(val: i64) -> Self {
            let m = Ei64::magic() ^ val;
            Self {
                status: m ^ val,
                val: Box::new(Ei64::new_basic(val)),
            }
        }
        #[inline(always)]
        pub fn new_cs(val: i64, c1: Self) -> Self {
            let m = Ei64::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Ei64::new_cs(val, c1)),
            }
        }
        #[inline(always)]
        pub fn new_sc(val: i64, c2: Self) -> Self {
            let m = Ei64::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Ei64::new_sc(val, c2)),
            }
        }
        #[inline(always)]
        pub fn new(val: i64) -> Self {
            let m = Ei64::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Ei64::new_cc(Self::new_basic(val ^ m), Self::new_basic(m))),
            }
        }
        #[inline(always)]
        pub fn new_cssc(val: i64) -> Self {
            let m = Ei64::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(
                    Ei64::new_cc(
                        Self::new_cs(val ^ m, Self::new_basic(m ^ val ^ Self::MAGIC)),
                        Self::new_sc(m, Self::new_basic(val ^ Self::MAGIC)),
                    ),
                ),
            }
        }
        #[inline(always)]
        pub fn from_raw(tuple: (i64, Ei64)) -> Self {
            Self {
                status: tuple.0,
                val: Box::new(tuple.1),
            }
        }
        #[inline(always)]
        pub fn into_raw(self) -> (i64, Ei64) {
            (self.status, *self.val)
        }
        #[inline(always)]
        pub fn value(&self) -> i64 {
            self.val.value()
        }
        pub fn assign(&mut self, mut val: i64) {
            if self.status & 31 == 0 {
                let tmp = 3511 as i64 + self.value().wrapping_mul(Self::MAGIC);
                self.status += tmp & (-32i128) as i64;
                val ^= self.value() ^ tmp;
                match *self.val {
                    Ei64::SS(ref mut a, ref mut b) => {
                        *a ^= val;
                        *b ^= tmp;
                    }
                    Ei64::SC(ref mut a, ref mut b) | Ei64::CS(ref mut b, ref mut a) => {
                        *a ^= val;
                        b.assign(tmp ^ b.value())
                    }
                    Ei64::CC(ref mut a, ref mut b) => {
                        a.assign(val ^ a.value());
                        b.assign(tmp ^ b.value())
                    }
                }
            } else {
                val ^= self.value();
                if self.status & 32 == 0 {
                    match *self.val {
                        Ei64::SS(ref mut a, _) | Ei64::SC(ref mut a, _) => *a ^= val,
                        Ei64::CS(ref mut a, _) | Ei64::CC(ref mut a, _) => {
                            a.assign(val ^ a.value())
                        }
                    }
                } else {
                    match *self.val {
                        Ei64::SS(_, ref mut a) | Ei64::CS(_, ref mut a) => *a ^= val,
                        Ei64::SC(_, ref mut a) | Ei64::CC(_, ref mut a) => {
                            a.assign(val ^ a.value())
                        }
                    }
                }
            }
            self.status += Self::MAGIC;
        }
    }
    impl std::fmt::Display for Oi64 {
        #[inline(always)]
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
            self.value().fmt(f)
        }
    }
    impl CustomAssign<i64> for Oi64 {
        #[inline(always)]
        fn custom_assign(&mut self, rhs: i64) {
            self.assign(rhs);
        }
    }
    impl CustomInitialize<i64> for Oi64 {
        #[inline(always)]
        fn custom_initialize(rhs: i64) -> Self {
            Self::new(rhs)
        }
    }
    default impl<T: Into<i64>> CustomAssign<T> for Oi64 {
        #[inline(always)]
        default fn custom_assign(&mut self, rhs: T) {
            self.assign(rhs.into());
        }
    }
    default impl<T: Into<i64>> CustomInitialize<T> for Oi64 {
        #[inline(always)]
        default fn custom_initialize(rhs: T) -> Self {
            Self::new(rhs.into())
        }
    }
    impl<T> AddAssign<T> for Oi64
    where
        i64: Add<T, Output = i64>,
    {
        #[inline(always)]
        fn add_assign(&mut self, rhs: T) {
            self.assign(self.value().add(rhs))
        }
    }
    impl AddAssign for Oi64 {
        #[inline(always)]
        fn add_assign(&mut self, rhs: Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl AddAssign<&Oi64> for Oi64 {
        #[inline(always)]
        fn add_assign(&mut self, rhs: &Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl Add<Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn add(self, rhs: Oi64) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn add(self, rhs: Oi64) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn add(self, rhs: Oi64) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn add(self, rhs: &Oi64) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn add(self, rhs: &Oi64) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn add(self, rhs: &Oi64) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn add(self, rhs: &mut Oi64) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn add(self, rhs: &mut Oi64) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn add(self, rhs: &mut Oi64) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn add(self, rhs: i64) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn add(self, rhs: i64) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn add(self, rhs: i64) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<&i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn add(self, rhs: &i64) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn add(self, rhs: &i64) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn add(self, rhs: &i64) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn add(self, rhs: &mut i64) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn add(self, rhs: &mut i64) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn add(self, rhs: &mut i64) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl<T> SubAssign<T> for Oi64
    where
        i64: Sub<T, Output = i64>,
    {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: T) {
            self.assign(self.value().sub(rhs))
        }
    }
    impl SubAssign for Oi64 {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl SubAssign<&Oi64> for Oi64 {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: &Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl Sub<Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn sub(self, rhs: Oi64) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn sub(self, rhs: Oi64) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn sub(self, rhs: Oi64) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn sub(self, rhs: &Oi64) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn sub(self, rhs: &Oi64) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn sub(self, rhs: &Oi64) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn sub(self, rhs: &mut Oi64) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn sub(self, rhs: &mut Oi64) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn sub(self, rhs: &mut Oi64) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn sub(self, rhs: i64) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn sub(self, rhs: i64) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn sub(self, rhs: i64) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<&i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn sub(self, rhs: &i64) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn sub(self, rhs: &i64) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn sub(self, rhs: &i64) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn sub(self, rhs: &mut i64) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn sub(self, rhs: &mut i64) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn sub(self, rhs: &mut i64) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl<T> MulAssign<T> for Oi64
    where
        i64: Mul<T, Output = i64>,
    {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: T) {
            self.assign(self.value().mul(rhs))
        }
    }
    impl MulAssign for Oi64 {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl MulAssign<&Oi64> for Oi64 {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: &Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl Mul<Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn mul(self, rhs: Oi64) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn mul(self, rhs: Oi64) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn mul(self, rhs: Oi64) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn mul(self, rhs: &Oi64) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn mul(self, rhs: &Oi64) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn mul(self, rhs: &Oi64) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn mul(self, rhs: &mut Oi64) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn mul(self, rhs: &mut Oi64) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn mul(self, rhs: &mut Oi64) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn mul(self, rhs: i64) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn mul(self, rhs: i64) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn mul(self, rhs: i64) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<&i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn mul(self, rhs: &i64) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn mul(self, rhs: &i64) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn mul(self, rhs: &i64) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn mul(self, rhs: &mut i64) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn mul(self, rhs: &mut i64) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn mul(self, rhs: &mut i64) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl<T> DivAssign<T> for Oi64
    where
        i64: Div<T, Output = i64>,
    {
        #[inline(always)]
        fn div_assign(&mut self, rhs: T) {
            self.assign(self.value().div(rhs))
        }
    }
    impl DivAssign for Oi64 {
        #[inline(always)]
        fn div_assign(&mut self, rhs: Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl DivAssign<&Oi64> for Oi64 {
        #[inline(always)]
        fn div_assign(&mut self, rhs: &Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl Div<Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn div(self, rhs: Oi64) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn div(self, rhs: Oi64) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn div(self, rhs: Oi64) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn div(self, rhs: &Oi64) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn div(self, rhs: &Oi64) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn div(self, rhs: &Oi64) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn div(self, rhs: &mut Oi64) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn div(self, rhs: &mut Oi64) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn div(self, rhs: &mut Oi64) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn div(self, rhs: i64) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn div(self, rhs: i64) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn div(self, rhs: i64) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<&i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn div(self, rhs: &i64) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn div(self, rhs: &i64) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn div(self, rhs: &i64) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn div(self, rhs: &mut i64) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn div(self, rhs: &mut i64) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn div(self, rhs: &mut i64) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl<T> RemAssign<T> for Oi64
    where
        i64: Rem<T, Output = i64>,
    {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: T) {
            self.assign(self.value().rem(rhs))
        }
    }
    impl RemAssign for Oi64 {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl RemAssign<&Oi64> for Oi64 {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: &Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl Rem<Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn rem(self, rhs: Oi64) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn rem(self, rhs: Oi64) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn rem(self, rhs: Oi64) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn rem(self, rhs: &Oi64) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn rem(self, rhs: &Oi64) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn rem(self, rhs: &Oi64) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn rem(self, rhs: &mut Oi64) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn rem(self, rhs: &mut Oi64) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn rem(self, rhs: &mut Oi64) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn rem(self, rhs: i64) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn rem(self, rhs: i64) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn rem(self, rhs: i64) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<&i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn rem(self, rhs: &i64) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn rem(self, rhs: &i64) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn rem(self, rhs: &i64) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn rem(self, rhs: &mut i64) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn rem(self, rhs: &mut i64) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn rem(self, rhs: &mut i64) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl<T> ShlAssign<T> for Oi64
    where
        i64: Shl<T, Output = i64>,
    {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: T) {
            self.assign(self.value().shl(rhs))
        }
    }
    impl ShlAssign for Oi64 {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl ShlAssign<&Oi64> for Oi64 {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl Shl<Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shl(self, rhs: Oi64) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shl(self, rhs: Oi64) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shl(self, rhs: Oi64) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shl(self, rhs: &Oi64) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shl(self, rhs: &Oi64) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shl(self, rhs: &Oi64) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shl(self, rhs: &mut Oi64) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shl(self, rhs: &mut Oi64) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shl(self, rhs: &mut Oi64) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shl(self, rhs: i64) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shl(self, rhs: i64) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shl(self, rhs: i64) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<&i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shl(self, rhs: &i64) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shl(self, rhs: &i64) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shl(self, rhs: &i64) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shl(self, rhs: &mut i64) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shl(self, rhs: &mut i64) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shl(self, rhs: &mut i64) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl<T> ShrAssign<T> for Oi64
    where
        i64: Shr<T, Output = i64>,
    {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: T) {
            self.assign(self.value().shr(rhs))
        }
    }
    impl ShrAssign for Oi64 {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl ShrAssign<&Oi64> for Oi64 {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl Shr<Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shr(self, rhs: Oi64) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shr(self, rhs: Oi64) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shr(self, rhs: Oi64) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shr(self, rhs: &Oi64) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shr(self, rhs: &Oi64) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shr(self, rhs: &Oi64) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shr(self, rhs: &mut Oi64) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shr(self, rhs: &mut Oi64) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shr(self, rhs: &mut Oi64) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shr(self, rhs: i64) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shr(self, rhs: i64) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shr(self, rhs: i64) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<&i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shr(self, rhs: &i64) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shr(self, rhs: &i64) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shr(self, rhs: &i64) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shr(self, rhs: &mut i64) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shr(self, rhs: &mut i64) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn shr(self, rhs: &mut i64) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl<T> BitAndAssign<T> for Oi64
    where
        i64: BitAnd<T, Output = i64>,
    {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: T) {
            self.assign(self.value().bitand(rhs))
        }
    }
    impl BitAndAssign for Oi64 {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAndAssign<&Oi64> for Oi64 {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAnd<Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitand(self, rhs: Oi64) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitand(self, rhs: Oi64) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitand(self, rhs: Oi64) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitand(self, rhs: &Oi64) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitand(self, rhs: &Oi64) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitand(self, rhs: &Oi64) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitand(self, rhs: &mut Oi64) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitand(self, rhs: &mut Oi64) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitand(self, rhs: &mut Oi64) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitand(self, rhs: i64) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitand(self, rhs: i64) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitand(self, rhs: i64) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<&i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitand(self, rhs: &i64) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitand(self, rhs: &i64) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitand(self, rhs: &i64) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitand(self, rhs: &mut i64) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitand(self, rhs: &mut i64) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitand(self, rhs: &mut i64) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl<T> BitOrAssign<T> for Oi64
    where
        i64: BitOr<T, Output = i64>,
    {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitor(rhs))
        }
    }
    impl BitOrAssign for Oi64 {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOrAssign<&Oi64> for Oi64 {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOr<Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitor(self, rhs: Oi64) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitor(self, rhs: Oi64) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitor(self, rhs: Oi64) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitor(self, rhs: &Oi64) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitor(self, rhs: &Oi64) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitor(self, rhs: &Oi64) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitor(self, rhs: &mut Oi64) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitor(self, rhs: &mut Oi64) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitor(self, rhs: &mut Oi64) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitor(self, rhs: i64) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitor(self, rhs: i64) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitor(self, rhs: i64) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<&i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitor(self, rhs: &i64) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitor(self, rhs: &i64) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitor(self, rhs: &i64) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitor(self, rhs: &mut i64) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitor(self, rhs: &mut i64) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitor(self, rhs: &mut i64) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl<T> BitXorAssign<T> for Oi64
    where
        i64: BitXor<T, Output = i64>,
    {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitxor(rhs))
        }
    }
    impl BitXorAssign for Oi64 {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXorAssign<&Oi64> for Oi64 {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXor<Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitxor(self, rhs: Oi64) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitxor(self, rhs: Oi64) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitxor(self, rhs: Oi64) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitxor(self, rhs: &Oi64) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitxor(self, rhs: &Oi64) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitxor(self, rhs: &Oi64) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Oi64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Oi64) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Oi64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Oi64) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Oi64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Oi64) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitxor(self, rhs: i64) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitxor(self, rhs: i64) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitxor(self, rhs: i64) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<&i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitxor(self, rhs: &i64) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitxor(self, rhs: &i64) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitxor(self, rhs: &i64) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut i64> for Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitxor(self, rhs: &mut i64) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut i64> for &Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitxor(self, rhs: &mut i64) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut i64> for &mut Oi64 {
        type Output = i64;
        #[inline(always)]
        fn bitxor(self, rhs: &mut i64) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl std::cmp::PartialEq for Oi64 {
        fn eq(&self, rhs: &Self) -> bool {
            self.value() == rhs.value()
        }
        fn ne(&self, rhs: &Self) -> bool {
            self.value() != rhs.value()
        }
    }
    impl std::cmp::Eq for Oi64 {}
    impl std::cmp::PartialEq<i64> for Oi64 {
        fn eq(&self, rhs: &i64) -> bool {
            self.value() == *rhs
        }
    }
    impl std::cmp::PartialEq<Oi64> for i64 {
        fn eq(&self, rhs: &Oi64) -> bool {
            *self == rhs.value()
        }
    }
    impl std::cmp::PartialOrd for Oi64 {
        fn partial_cmp(&self, rhs: &Self) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Self) -> bool {
            self.value() < rhs.value()
        }
        fn le(&self, rhs: &Self) -> bool {
            self.value() <= rhs.value()
        }
        fn gt(&self, rhs: &Self) -> bool {
            self.value() > rhs.value()
        }
        fn ge(&self, rhs: &Self) -> bool {
            self.value() >= rhs.value()
        }
    }
    impl std::cmp::PartialOrd<i64> for Oi64 {
        fn partial_cmp(&self, rhs: &i64) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(rhs)
        }
        fn lt(&self, rhs: &i64) -> bool {
            self.value() < *rhs
        }
        fn le(&self, rhs: &i64) -> bool {
            self.value() <= *rhs
        }
        fn gt(&self, rhs: &i64) -> bool {
            self.value() > *rhs
        }
        fn ge(&self, rhs: &i64) -> bool {
            self.value() >= *rhs
        }
    }
    impl std::cmp::PartialOrd<Oi64> for i64 {
        fn partial_cmp(&self, rhs: &Oi64) -> Option<std::cmp::Ordering> {
            self.partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Oi64) -> bool {
            *self < rhs.value()
        }
        fn le(&self, rhs: &Oi64) -> bool {
            *self <= rhs.value()
        }
        fn gt(&self, rhs: &Oi64) -> bool {
            *self > rhs.value()
        }
        fn ge(&self, rhs: &Oi64) -> bool {
            *self >= rhs.value()
        }
    }
    impl std::cmp::Ord for Oi64 {
        fn cmp(&self, rhs: &Self) -> std::cmp::Ordering {
            self.value().cmp(&rhs.value())
        }
    }
}
pub use oei64::{Oi64, Ei64};
pub mod oei128 {
    use std::ops::*;
    use crate::custom_ops::{CustomInitialize, CustomAssign};
    static MAGIC: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(
        (7895123i128 | (7895123i128 << 60)) as usize,
    );
    ///Ei128 is the basic storage unit of Oi128
    /// it would prevent Cheat Engine from figure out what is changed, thus stop Cheat Engine
    /// modify the value.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub enum Ei128 {
        SS(i128, i128),
        SC(i128, Oi128),
        CS(Oi128, i128),
        CC(Oi128, Oi128),
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Ei128 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            match self {
                Self::SS(__self_0, __self_1) => {
                    Ei128::SS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    Ei128::SC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    Ei128::CS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    Ei128::CC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Ei128 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            match self {
                Self::SS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SC",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CC",
                        __self_0,
                        &__self_1,
                    )
                }
            }
        }
    }
    ///Oi128 is the obfuscate version of i128
    /// it acts quite like the original primitive type, but will prevent most Cheat Engine user
    /// from modifying it unless they are very familar with both Rust program and your code.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub struct Oi128 {
        pub status: i128,
        pub val: Box<Ei128>,
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Oi128 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            Oi128 {
                status: ::core::clone::Clone::clone(&self.status),
                val: ::core::clone::Clone::clone(&self.val),
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Oi128 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(
                f,
                "Oi128 status val",
                &self.status,
                &&self.val,
            )
        }
    }
    impl Ei128 {
        fn _magic() -> i128 {
            let a = ();
            &a as *const () as i128
        }
        fn magic() -> i128 {
            use std::sync::atomic::Ordering::Relaxed;
            let c = MAGIC.load(Relaxed);
            let next = c.wrapping_mul(c.wrapping_add(1)).wrapping_mul(6).wrapping_add(1);
            let next = if next == c { Self::_magic() as usize } else { next };
            MAGIC.store(next, Relaxed);
            c as i128
        }
        #[inline(always)]
        fn new_basic(val: i128) -> Self {
            let m = Self::magic().wrapping_mul(val);
            Self::SS(m, val ^ m)
        }
        #[inline(always)]
        fn new_sc(val: i128, c2: Oi128) -> Self {
            Self::SC(val ^ c2.value(), c2)
        }
        #[inline(always)]
        fn new_cs(mut val: i128, c1: Oi128) -> Self {
            val ^= c1.value();
            Self::CS(c1, val)
        }
        #[inline(always)]
        fn new_cc(c1: Oi128, c2: Oi128) -> Self {
            Self::CC(c1, c2)
        }
        #[inline(always)]
        fn value(&self) -> i128 {
            match self {
                Self::SS(a, b) => a ^ b,
                Self::SC(a, b) => a ^ b.value(),
                Self::CS(a, b) => a.value() ^ b,
                Self::CC(a, b) => a.value() ^ b.value(),
            }
        }
    }
    impl Oi128 {
        pub const MAGIC: i128 = (7895123i128 | (7895123i128 << 60)) as i128;
        #[inline(always)]
        pub fn new_basic(val: i128) -> Self {
            let m = Ei128::magic() ^ val;
            Self {
                status: m ^ val,
                val: Box::new(Ei128::new_basic(val)),
            }
        }
        #[inline(always)]
        pub fn new_cs(val: i128, c1: Self) -> Self {
            let m = Ei128::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Ei128::new_cs(val, c1)),
            }
        }
        #[inline(always)]
        pub fn new_sc(val: i128, c2: Self) -> Self {
            let m = Ei128::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Ei128::new_sc(val, c2)),
            }
        }
        #[inline(always)]
        pub fn new(val: i128) -> Self {
            let m = Ei128::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(
                    Ei128::new_cc(Self::new_basic(val ^ m), Self::new_basic(m)),
                ),
            }
        }
        #[inline(always)]
        pub fn new_cssc(val: i128) -> Self {
            let m = Ei128::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(
                    Ei128::new_cc(
                        Self::new_cs(val ^ m, Self::new_basic(m ^ val ^ Self::MAGIC)),
                        Self::new_sc(m, Self::new_basic(val ^ Self::MAGIC)),
                    ),
                ),
            }
        }
        #[inline(always)]
        pub fn from_raw(tuple: (i128, Ei128)) -> Self {
            Self {
                status: tuple.0,
                val: Box::new(tuple.1),
            }
        }
        #[inline(always)]
        pub fn into_raw(self) -> (i128, Ei128) {
            (self.status, *self.val)
        }
        #[inline(always)]
        pub fn value(&self) -> i128 {
            self.val.value()
        }
        pub fn assign(&mut self, mut val: i128) {
            if self.status & 31 == 0 {
                let tmp = 3511 as i128 + self.value().wrapping_mul(Self::MAGIC);
                self.status += tmp & (-32i128) as i128;
                val ^= self.value() ^ tmp;
                match *self.val {
                    Ei128::SS(ref mut a, ref mut b) => {
                        *a ^= val;
                        *b ^= tmp;
                    }
                    Ei128::SC(ref mut a, ref mut b)
                    | Ei128::CS(ref mut b, ref mut a) => {
                        *a ^= val;
                        b.assign(tmp ^ b.value())
                    }
                    Ei128::CC(ref mut a, ref mut b) => {
                        a.assign(val ^ a.value());
                        b.assign(tmp ^ b.value())
                    }
                }
            } else {
                val ^= self.value();
                if self.status & 32 == 0 {
                    match *self.val {
                        Ei128::SS(ref mut a, _) | Ei128::SC(ref mut a, _) => *a ^= val,
                        Ei128::CS(ref mut a, _) | Ei128::CC(ref mut a, _) => {
                            a.assign(val ^ a.value())
                        }
                    }
                } else {
                    match *self.val {
                        Ei128::SS(_, ref mut a) | Ei128::CS(_, ref mut a) => *a ^= val,
                        Ei128::SC(_, ref mut a) | Ei128::CC(_, ref mut a) => {
                            a.assign(val ^ a.value())
                        }
                    }
                }
            }
            self.status += Self::MAGIC;
        }
    }
    impl std::fmt::Display for Oi128 {
        #[inline(always)]
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
            self.value().fmt(f)
        }
    }
    impl CustomAssign<i128> for Oi128 {
        #[inline(always)]
        fn custom_assign(&mut self, rhs: i128) {
            self.assign(rhs);
        }
    }
    impl CustomInitialize<i128> for Oi128 {
        #[inline(always)]
        fn custom_initialize(rhs: i128) -> Self {
            Self::new(rhs)
        }
    }
    default impl<T: Into<i128>> CustomAssign<T> for Oi128 {
        #[inline(always)]
        default fn custom_assign(&mut self, rhs: T) {
            self.assign(rhs.into());
        }
    }
    default impl<T: Into<i128>> CustomInitialize<T> for Oi128 {
        #[inline(always)]
        default fn custom_initialize(rhs: T) -> Self {
            Self::new(rhs.into())
        }
    }
    impl<T> AddAssign<T> for Oi128
    where
        i128: Add<T, Output = i128>,
    {
        #[inline(always)]
        fn add_assign(&mut self, rhs: T) {
            self.assign(self.value().add(rhs))
        }
    }
    impl AddAssign for Oi128 {
        #[inline(always)]
        fn add_assign(&mut self, rhs: Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl AddAssign<&Oi128> for Oi128 {
        #[inline(always)]
        fn add_assign(&mut self, rhs: &Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl Add<Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn add(self, rhs: Oi128) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn add(self, rhs: Oi128) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn add(self, rhs: Oi128) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn add(self, rhs: &Oi128) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn add(self, rhs: &Oi128) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn add(self, rhs: &Oi128) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn add(self, rhs: &mut Oi128) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn add(self, rhs: &mut Oi128) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn add(self, rhs: &mut Oi128) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn add(self, rhs: i128) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn add(self, rhs: i128) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn add(self, rhs: i128) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<&i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn add(self, rhs: &i128) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn add(self, rhs: &i128) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn add(self, rhs: &i128) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn add(self, rhs: &mut i128) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn add(self, rhs: &mut i128) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn add(self, rhs: &mut i128) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl<T> SubAssign<T> for Oi128
    where
        i128: Sub<T, Output = i128>,
    {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: T) {
            self.assign(self.value().sub(rhs))
        }
    }
    impl SubAssign for Oi128 {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl SubAssign<&Oi128> for Oi128 {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: &Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl Sub<Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn sub(self, rhs: Oi128) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn sub(self, rhs: Oi128) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn sub(self, rhs: Oi128) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn sub(self, rhs: &Oi128) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn sub(self, rhs: &Oi128) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn sub(self, rhs: &Oi128) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn sub(self, rhs: &mut Oi128) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn sub(self, rhs: &mut Oi128) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn sub(self, rhs: &mut Oi128) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn sub(self, rhs: i128) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn sub(self, rhs: i128) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn sub(self, rhs: i128) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<&i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn sub(self, rhs: &i128) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn sub(self, rhs: &i128) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn sub(self, rhs: &i128) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn sub(self, rhs: &mut i128) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn sub(self, rhs: &mut i128) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn sub(self, rhs: &mut i128) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl<T> MulAssign<T> for Oi128
    where
        i128: Mul<T, Output = i128>,
    {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: T) {
            self.assign(self.value().mul(rhs))
        }
    }
    impl MulAssign for Oi128 {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl MulAssign<&Oi128> for Oi128 {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: &Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl Mul<Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn mul(self, rhs: Oi128) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn mul(self, rhs: Oi128) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn mul(self, rhs: Oi128) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn mul(self, rhs: &Oi128) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn mul(self, rhs: &Oi128) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn mul(self, rhs: &Oi128) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn mul(self, rhs: &mut Oi128) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn mul(self, rhs: &mut Oi128) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn mul(self, rhs: &mut Oi128) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn mul(self, rhs: i128) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn mul(self, rhs: i128) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn mul(self, rhs: i128) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<&i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn mul(self, rhs: &i128) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn mul(self, rhs: &i128) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn mul(self, rhs: &i128) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn mul(self, rhs: &mut i128) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn mul(self, rhs: &mut i128) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn mul(self, rhs: &mut i128) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl<T> DivAssign<T> for Oi128
    where
        i128: Div<T, Output = i128>,
    {
        #[inline(always)]
        fn div_assign(&mut self, rhs: T) {
            self.assign(self.value().div(rhs))
        }
    }
    impl DivAssign for Oi128 {
        #[inline(always)]
        fn div_assign(&mut self, rhs: Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl DivAssign<&Oi128> for Oi128 {
        #[inline(always)]
        fn div_assign(&mut self, rhs: &Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl Div<Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn div(self, rhs: Oi128) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn div(self, rhs: Oi128) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn div(self, rhs: Oi128) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn div(self, rhs: &Oi128) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn div(self, rhs: &Oi128) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn div(self, rhs: &Oi128) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn div(self, rhs: &mut Oi128) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn div(self, rhs: &mut Oi128) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn div(self, rhs: &mut Oi128) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn div(self, rhs: i128) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn div(self, rhs: i128) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn div(self, rhs: i128) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<&i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn div(self, rhs: &i128) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn div(self, rhs: &i128) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn div(self, rhs: &i128) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn div(self, rhs: &mut i128) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn div(self, rhs: &mut i128) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn div(self, rhs: &mut i128) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl<T> RemAssign<T> for Oi128
    where
        i128: Rem<T, Output = i128>,
    {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: T) {
            self.assign(self.value().rem(rhs))
        }
    }
    impl RemAssign for Oi128 {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl RemAssign<&Oi128> for Oi128 {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: &Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl Rem<Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn rem(self, rhs: Oi128) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn rem(self, rhs: Oi128) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn rem(self, rhs: Oi128) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn rem(self, rhs: &Oi128) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn rem(self, rhs: &Oi128) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn rem(self, rhs: &Oi128) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn rem(self, rhs: &mut Oi128) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn rem(self, rhs: &mut Oi128) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn rem(self, rhs: &mut Oi128) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn rem(self, rhs: i128) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn rem(self, rhs: i128) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn rem(self, rhs: i128) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<&i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn rem(self, rhs: &i128) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn rem(self, rhs: &i128) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn rem(self, rhs: &i128) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn rem(self, rhs: &mut i128) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn rem(self, rhs: &mut i128) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn rem(self, rhs: &mut i128) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl<T> ShlAssign<T> for Oi128
    where
        i128: Shl<T, Output = i128>,
    {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: T) {
            self.assign(self.value().shl(rhs))
        }
    }
    impl ShlAssign for Oi128 {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl ShlAssign<&Oi128> for Oi128 {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl Shl<Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shl(self, rhs: Oi128) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shl(self, rhs: Oi128) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shl(self, rhs: Oi128) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shl(self, rhs: &Oi128) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shl(self, rhs: &Oi128) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shl(self, rhs: &Oi128) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shl(self, rhs: &mut Oi128) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shl(self, rhs: &mut Oi128) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shl(self, rhs: &mut Oi128) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shl(self, rhs: i128) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shl(self, rhs: i128) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shl(self, rhs: i128) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<&i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shl(self, rhs: &i128) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shl(self, rhs: &i128) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shl(self, rhs: &i128) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shl(self, rhs: &mut i128) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shl(self, rhs: &mut i128) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shl(self, rhs: &mut i128) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl<T> ShrAssign<T> for Oi128
    where
        i128: Shr<T, Output = i128>,
    {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: T) {
            self.assign(self.value().shr(rhs))
        }
    }
    impl ShrAssign for Oi128 {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl ShrAssign<&Oi128> for Oi128 {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl Shr<Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shr(self, rhs: Oi128) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shr(self, rhs: Oi128) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shr(self, rhs: Oi128) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shr(self, rhs: &Oi128) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shr(self, rhs: &Oi128) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shr(self, rhs: &Oi128) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shr(self, rhs: &mut Oi128) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shr(self, rhs: &mut Oi128) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shr(self, rhs: &mut Oi128) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shr(self, rhs: i128) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shr(self, rhs: i128) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shr(self, rhs: i128) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<&i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shr(self, rhs: &i128) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shr(self, rhs: &i128) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shr(self, rhs: &i128) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shr(self, rhs: &mut i128) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shr(self, rhs: &mut i128) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn shr(self, rhs: &mut i128) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl<T> BitAndAssign<T> for Oi128
    where
        i128: BitAnd<T, Output = i128>,
    {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: T) {
            self.assign(self.value().bitand(rhs))
        }
    }
    impl BitAndAssign for Oi128 {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAndAssign<&Oi128> for Oi128 {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAnd<Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitand(self, rhs: Oi128) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitand(self, rhs: Oi128) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitand(self, rhs: Oi128) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitand(self, rhs: &Oi128) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitand(self, rhs: &Oi128) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitand(self, rhs: &Oi128) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitand(self, rhs: &mut Oi128) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitand(self, rhs: &mut Oi128) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitand(self, rhs: &mut Oi128) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitand(self, rhs: i128) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitand(self, rhs: i128) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitand(self, rhs: i128) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<&i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitand(self, rhs: &i128) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitand(self, rhs: &i128) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitand(self, rhs: &i128) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitand(self, rhs: &mut i128) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitand(self, rhs: &mut i128) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitand(self, rhs: &mut i128) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl<T> BitOrAssign<T> for Oi128
    where
        i128: BitOr<T, Output = i128>,
    {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitor(rhs))
        }
    }
    impl BitOrAssign for Oi128 {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOrAssign<&Oi128> for Oi128 {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOr<Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitor(self, rhs: Oi128) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitor(self, rhs: Oi128) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitor(self, rhs: Oi128) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitor(self, rhs: &Oi128) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitor(self, rhs: &Oi128) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitor(self, rhs: &Oi128) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitor(self, rhs: &mut Oi128) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitor(self, rhs: &mut Oi128) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitor(self, rhs: &mut Oi128) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitor(self, rhs: i128) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitor(self, rhs: i128) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitor(self, rhs: i128) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<&i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitor(self, rhs: &i128) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitor(self, rhs: &i128) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitor(self, rhs: &i128) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitor(self, rhs: &mut i128) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitor(self, rhs: &mut i128) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitor(self, rhs: &mut i128) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl<T> BitXorAssign<T> for Oi128
    where
        i128: BitXor<T, Output = i128>,
    {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitxor(rhs))
        }
    }
    impl BitXorAssign for Oi128 {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXorAssign<&Oi128> for Oi128 {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXor<Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitxor(self, rhs: Oi128) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitxor(self, rhs: Oi128) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitxor(self, rhs: Oi128) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitxor(self, rhs: &Oi128) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitxor(self, rhs: &Oi128) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitxor(self, rhs: &Oi128) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Oi128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Oi128) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Oi128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Oi128) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Oi128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Oi128) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitxor(self, rhs: i128) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitxor(self, rhs: i128) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitxor(self, rhs: i128) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<&i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitxor(self, rhs: &i128) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitxor(self, rhs: &i128) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitxor(self, rhs: &i128) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut i128> for Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitxor(self, rhs: &mut i128) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut i128> for &Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitxor(self, rhs: &mut i128) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut i128> for &mut Oi128 {
        type Output = i128;
        #[inline(always)]
        fn bitxor(self, rhs: &mut i128) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl std::cmp::PartialEq for Oi128 {
        fn eq(&self, rhs: &Self) -> bool {
            self.value() == rhs.value()
        }
        fn ne(&self, rhs: &Self) -> bool {
            self.value() != rhs.value()
        }
    }
    impl std::cmp::Eq for Oi128 {}
    impl std::cmp::PartialEq<i128> for Oi128 {
        fn eq(&self, rhs: &i128) -> bool {
            self.value() == *rhs
        }
    }
    impl std::cmp::PartialEq<Oi128> for i128 {
        fn eq(&self, rhs: &Oi128) -> bool {
            *self == rhs.value()
        }
    }
    impl std::cmp::PartialOrd for Oi128 {
        fn partial_cmp(&self, rhs: &Self) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Self) -> bool {
            self.value() < rhs.value()
        }
        fn le(&self, rhs: &Self) -> bool {
            self.value() <= rhs.value()
        }
        fn gt(&self, rhs: &Self) -> bool {
            self.value() > rhs.value()
        }
        fn ge(&self, rhs: &Self) -> bool {
            self.value() >= rhs.value()
        }
    }
    impl std::cmp::PartialOrd<i128> for Oi128 {
        fn partial_cmp(&self, rhs: &i128) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(rhs)
        }
        fn lt(&self, rhs: &i128) -> bool {
            self.value() < *rhs
        }
        fn le(&self, rhs: &i128) -> bool {
            self.value() <= *rhs
        }
        fn gt(&self, rhs: &i128) -> bool {
            self.value() > *rhs
        }
        fn ge(&self, rhs: &i128) -> bool {
            self.value() >= *rhs
        }
    }
    impl std::cmp::PartialOrd<Oi128> for i128 {
        fn partial_cmp(&self, rhs: &Oi128) -> Option<std::cmp::Ordering> {
            self.partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Oi128) -> bool {
            *self < rhs.value()
        }
        fn le(&self, rhs: &Oi128) -> bool {
            *self <= rhs.value()
        }
        fn gt(&self, rhs: &Oi128) -> bool {
            *self > rhs.value()
        }
        fn ge(&self, rhs: &Oi128) -> bool {
            *self >= rhs.value()
        }
    }
    impl std::cmp::Ord for Oi128 {
        fn cmp(&self, rhs: &Self) -> std::cmp::Ordering {
            self.value().cmp(&rhs.value())
        }
    }
}
pub use oei128::{Oi128, Ei128};
pub mod oeisize {
    use std::ops::*;
    use crate::custom_ops::{CustomInitialize, CustomAssign};
    static MAGIC: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(
        (7895123i128 | (7895123i128 << 60)) as usize,
    );
    ///Eisize is the basic storage unit of Oisize
    /// it would prevent Cheat Engine from figure out what is changed, thus stop Cheat Engine
    /// modify the value.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub enum Eisize {
        SS(isize, isize),
        SC(isize, Oisize),
        CS(Oisize, isize),
        CC(Oisize, Oisize),
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Eisize {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            match self {
                Self::SS(__self_0, __self_1) => {
                    Eisize::SS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    Eisize::SC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    Eisize::CS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    Eisize::CC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Eisize {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            match self {
                Self::SS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SC",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CC",
                        __self_0,
                        &__self_1,
                    )
                }
            }
        }
    }
    ///Oisize is the obfuscate version of isize
    /// it acts quite like the original primitive type, but will prevent most Cheat Engine user
    /// from modifying it unless they are very familar with both Rust program and your code.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub struct Oisize {
        pub status: isize,
        pub val: Box<Eisize>,
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Oisize {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            Oisize {
                status: ::core::clone::Clone::clone(&self.status),
                val: ::core::clone::Clone::clone(&self.val),
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Oisize {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(
                f,
                "Oisize status val",
                &self.status,
                &&self.val,
            )
        }
    }
    impl Eisize {
        fn _magic() -> isize {
            let a = ();
            &a as *const () as isize
        }
        fn magic() -> isize {
            use std::sync::atomic::Ordering::Relaxed;
            let c = MAGIC.load(Relaxed);
            let next = c.wrapping_mul(c.wrapping_add(1)).wrapping_mul(6).wrapping_add(1);
            let next = if next == c { Self::_magic() as usize } else { next };
            MAGIC.store(next, Relaxed);
            c as isize
        }
        #[inline(always)]
        fn new_basic(val: isize) -> Self {
            let m = Self::magic().wrapping_mul(val);
            Self::SS(m, val ^ m)
        }
        #[inline(always)]
        fn new_sc(val: isize, c2: Oisize) -> Self {
            Self::SC(val ^ c2.value(), c2)
        }
        #[inline(always)]
        fn new_cs(mut val: isize, c1: Oisize) -> Self {
            val ^= c1.value();
            Self::CS(c1, val)
        }
        #[inline(always)]
        fn new_cc(c1: Oisize, c2: Oisize) -> Self {
            Self::CC(c1, c2)
        }
        #[inline(always)]
        fn value(&self) -> isize {
            match self {
                Self::SS(a, b) => a ^ b,
                Self::SC(a, b) => a ^ b.value(),
                Self::CS(a, b) => a.value() ^ b,
                Self::CC(a, b) => a.value() ^ b.value(),
            }
        }
    }
    impl Oisize {
        pub const MAGIC: isize = (7895123i128 | (7895123i128 << 60)) as isize;
        #[inline(always)]
        pub fn new_basic(val: isize) -> Self {
            let m = Eisize::magic() ^ val;
            Self {
                status: m ^ val,
                val: Box::new(Eisize::new_basic(val)),
            }
        }
        #[inline(always)]
        pub fn new_cs(val: isize, c1: Self) -> Self {
            let m = Eisize::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Eisize::new_cs(val, c1)),
            }
        }
        #[inline(always)]
        pub fn new_sc(val: isize, c2: Self) -> Self {
            let m = Eisize::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Eisize::new_sc(val, c2)),
            }
        }
        #[inline(always)]
        pub fn new(val: isize) -> Self {
            let m = Eisize::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(
                    Eisize::new_cc(Self::new_basic(val ^ m), Self::new_basic(m)),
                ),
            }
        }
        #[inline(always)]
        pub fn new_cssc(val: isize) -> Self {
            let m = Eisize::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(
                    Eisize::new_cc(
                        Self::new_cs(val ^ m, Self::new_basic(m ^ val ^ Self::MAGIC)),
                        Self::new_sc(m, Self::new_basic(val ^ Self::MAGIC)),
                    ),
                ),
            }
        }
        #[inline(always)]
        pub fn from_raw(tuple: (isize, Eisize)) -> Self {
            Self {
                status: tuple.0,
                val: Box::new(tuple.1),
            }
        }
        #[inline(always)]
        pub fn into_raw(self) -> (isize, Eisize) {
            (self.status, *self.val)
        }
        #[inline(always)]
        pub fn value(&self) -> isize {
            self.val.value()
        }
        pub fn assign(&mut self, mut val: isize) {
            if self.status & 31 == 0 {
                let tmp = 3511 as isize + self.value().wrapping_mul(Self::MAGIC);
                self.status += tmp & (-32i128) as isize;
                val ^= self.value() ^ tmp;
                match *self.val {
                    Eisize::SS(ref mut a, ref mut b) => {
                        *a ^= val;
                        *b ^= tmp;
                    }
                    Eisize::SC(ref mut a, ref mut b)
                    | Eisize::CS(ref mut b, ref mut a) => {
                        *a ^= val;
                        b.assign(tmp ^ b.value())
                    }
                    Eisize::CC(ref mut a, ref mut b) => {
                        a.assign(val ^ a.value());
                        b.assign(tmp ^ b.value())
                    }
                }
            } else {
                val ^= self.value();
                if self.status & 32 == 0 {
                    match *self.val {
                        Eisize::SS(ref mut a, _) | Eisize::SC(ref mut a, _) => *a ^= val,
                        Eisize::CS(ref mut a, _) | Eisize::CC(ref mut a, _) => {
                            a.assign(val ^ a.value())
                        }
                    }
                } else {
                    match *self.val {
                        Eisize::SS(_, ref mut a) | Eisize::CS(_, ref mut a) => *a ^= val,
                        Eisize::SC(_, ref mut a) | Eisize::CC(_, ref mut a) => {
                            a.assign(val ^ a.value())
                        }
                    }
                }
            }
            self.status += Self::MAGIC;
        }
    }
    impl std::fmt::Display for Oisize {
        #[inline(always)]
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
            self.value().fmt(f)
        }
    }
    impl CustomAssign<isize> for Oisize {
        #[inline(always)]
        fn custom_assign(&mut self, rhs: isize) {
            self.assign(rhs);
        }
    }
    impl CustomInitialize<isize> for Oisize {
        #[inline(always)]
        fn custom_initialize(rhs: isize) -> Self {
            Self::new(rhs)
        }
    }
    default impl<T: Into<isize>> CustomAssign<T> for Oisize {
        #[inline(always)]
        default fn custom_assign(&mut self, rhs: T) {
            self.assign(rhs.into());
        }
    }
    default impl<T: Into<isize>> CustomInitialize<T> for Oisize {
        #[inline(always)]
        default fn custom_initialize(rhs: T) -> Self {
            Self::new(rhs.into())
        }
    }
    impl<T> AddAssign<T> for Oisize
    where
        isize: Add<T, Output = isize>,
    {
        #[inline(always)]
        fn add_assign(&mut self, rhs: T) {
            self.assign(self.value().add(rhs))
        }
    }
    impl AddAssign for Oisize {
        #[inline(always)]
        fn add_assign(&mut self, rhs: Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl AddAssign<&Oisize> for Oisize {
        #[inline(always)]
        fn add_assign(&mut self, rhs: &Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl Add<Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn add(self, rhs: Oisize) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn add(self, rhs: Oisize) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn add(self, rhs: Oisize) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn add(self, rhs: &Oisize) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn add(self, rhs: &Oisize) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn add(self, rhs: &Oisize) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn add(self, rhs: &mut Oisize) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn add(self, rhs: &mut Oisize) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn add(self, rhs: &mut Oisize) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn add(self, rhs: isize) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn add(self, rhs: isize) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn add(self, rhs: isize) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<&isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn add(self, rhs: &isize) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn add(self, rhs: &isize) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn add(self, rhs: &isize) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn add(self, rhs: &mut isize) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn add(self, rhs: &mut isize) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn add(self, rhs: &mut isize) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl<T> SubAssign<T> for Oisize
    where
        isize: Sub<T, Output = isize>,
    {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: T) {
            self.assign(self.value().sub(rhs))
        }
    }
    impl SubAssign for Oisize {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl SubAssign<&Oisize> for Oisize {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: &Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl Sub<Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn sub(self, rhs: Oisize) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn sub(self, rhs: Oisize) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn sub(self, rhs: Oisize) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn sub(self, rhs: &Oisize) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn sub(self, rhs: &Oisize) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn sub(self, rhs: &Oisize) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn sub(self, rhs: &mut Oisize) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn sub(self, rhs: &mut Oisize) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn sub(self, rhs: &mut Oisize) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn sub(self, rhs: isize) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn sub(self, rhs: isize) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn sub(self, rhs: isize) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<&isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn sub(self, rhs: &isize) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn sub(self, rhs: &isize) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn sub(self, rhs: &isize) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn sub(self, rhs: &mut isize) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn sub(self, rhs: &mut isize) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn sub(self, rhs: &mut isize) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl<T> MulAssign<T> for Oisize
    where
        isize: Mul<T, Output = isize>,
    {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: T) {
            self.assign(self.value().mul(rhs))
        }
    }
    impl MulAssign for Oisize {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl MulAssign<&Oisize> for Oisize {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: &Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl Mul<Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn mul(self, rhs: Oisize) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn mul(self, rhs: Oisize) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn mul(self, rhs: Oisize) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn mul(self, rhs: &Oisize) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn mul(self, rhs: &Oisize) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn mul(self, rhs: &Oisize) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn mul(self, rhs: &mut Oisize) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn mul(self, rhs: &mut Oisize) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn mul(self, rhs: &mut Oisize) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn mul(self, rhs: isize) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn mul(self, rhs: isize) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn mul(self, rhs: isize) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<&isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn mul(self, rhs: &isize) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn mul(self, rhs: &isize) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn mul(self, rhs: &isize) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn mul(self, rhs: &mut isize) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn mul(self, rhs: &mut isize) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn mul(self, rhs: &mut isize) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl<T> DivAssign<T> for Oisize
    where
        isize: Div<T, Output = isize>,
    {
        #[inline(always)]
        fn div_assign(&mut self, rhs: T) {
            self.assign(self.value().div(rhs))
        }
    }
    impl DivAssign for Oisize {
        #[inline(always)]
        fn div_assign(&mut self, rhs: Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl DivAssign<&Oisize> for Oisize {
        #[inline(always)]
        fn div_assign(&mut self, rhs: &Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl Div<Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn div(self, rhs: Oisize) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn div(self, rhs: Oisize) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn div(self, rhs: Oisize) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn div(self, rhs: &Oisize) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn div(self, rhs: &Oisize) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn div(self, rhs: &Oisize) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn div(self, rhs: &mut Oisize) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn div(self, rhs: &mut Oisize) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn div(self, rhs: &mut Oisize) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn div(self, rhs: isize) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn div(self, rhs: isize) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn div(self, rhs: isize) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<&isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn div(self, rhs: &isize) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn div(self, rhs: &isize) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn div(self, rhs: &isize) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn div(self, rhs: &mut isize) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn div(self, rhs: &mut isize) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn div(self, rhs: &mut isize) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl<T> RemAssign<T> for Oisize
    where
        isize: Rem<T, Output = isize>,
    {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: T) {
            self.assign(self.value().rem(rhs))
        }
    }
    impl RemAssign for Oisize {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl RemAssign<&Oisize> for Oisize {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: &Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl Rem<Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn rem(self, rhs: Oisize) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn rem(self, rhs: Oisize) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn rem(self, rhs: Oisize) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn rem(self, rhs: &Oisize) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn rem(self, rhs: &Oisize) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn rem(self, rhs: &Oisize) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn rem(self, rhs: &mut Oisize) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn rem(self, rhs: &mut Oisize) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn rem(self, rhs: &mut Oisize) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn rem(self, rhs: isize) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn rem(self, rhs: isize) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn rem(self, rhs: isize) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<&isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn rem(self, rhs: &isize) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn rem(self, rhs: &isize) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn rem(self, rhs: &isize) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn rem(self, rhs: &mut isize) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn rem(self, rhs: &mut isize) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn rem(self, rhs: &mut isize) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl<T> ShlAssign<T> for Oisize
    where
        isize: Shl<T, Output = isize>,
    {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: T) {
            self.assign(self.value().shl(rhs))
        }
    }
    impl ShlAssign for Oisize {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl ShlAssign<&Oisize> for Oisize {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl Shl<Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn shl(self, rhs: Oisize) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn shl(self, rhs: Oisize) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn shl(self, rhs: Oisize) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn shl(self, rhs: &Oisize) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn shl(self, rhs: &Oisize) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn shl(self, rhs: &Oisize) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn shl(self, rhs: &mut Oisize) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn shl(self, rhs: &mut Oisize) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn shl(self, rhs: &mut Oisize) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn shl(self, rhs: isize) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn shl(self, rhs: isize) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn shl(self, rhs: isize) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<&isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn shl(self, rhs: &isize) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn shl(self, rhs: &isize) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn shl(self, rhs: &isize) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn shl(self, rhs: &mut isize) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn shl(self, rhs: &mut isize) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn shl(self, rhs: &mut isize) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl<T> ShrAssign<T> for Oisize
    where
        isize: Shr<T, Output = isize>,
    {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: T) {
            self.assign(self.value().shr(rhs))
        }
    }
    impl ShrAssign for Oisize {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl ShrAssign<&Oisize> for Oisize {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl Shr<Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn shr(self, rhs: Oisize) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn shr(self, rhs: Oisize) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn shr(self, rhs: Oisize) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn shr(self, rhs: &Oisize) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn shr(self, rhs: &Oisize) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn shr(self, rhs: &Oisize) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn shr(self, rhs: &mut Oisize) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn shr(self, rhs: &mut Oisize) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn shr(self, rhs: &mut Oisize) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn shr(self, rhs: isize) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn shr(self, rhs: isize) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn shr(self, rhs: isize) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<&isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn shr(self, rhs: &isize) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn shr(self, rhs: &isize) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn shr(self, rhs: &isize) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn shr(self, rhs: &mut isize) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn shr(self, rhs: &mut isize) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn shr(self, rhs: &mut isize) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl<T> BitAndAssign<T> for Oisize
    where
        isize: BitAnd<T, Output = isize>,
    {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: T) {
            self.assign(self.value().bitand(rhs))
        }
    }
    impl BitAndAssign for Oisize {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAndAssign<&Oisize> for Oisize {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAnd<Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitand(self, rhs: Oisize) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitand(self, rhs: Oisize) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitand(self, rhs: Oisize) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitand(self, rhs: &Oisize) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitand(self, rhs: &Oisize) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitand(self, rhs: &Oisize) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitand(self, rhs: &mut Oisize) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitand(self, rhs: &mut Oisize) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitand(self, rhs: &mut Oisize) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitand(self, rhs: isize) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitand(self, rhs: isize) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitand(self, rhs: isize) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<&isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitand(self, rhs: &isize) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitand(self, rhs: &isize) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitand(self, rhs: &isize) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitand(self, rhs: &mut isize) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitand(self, rhs: &mut isize) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitand(self, rhs: &mut isize) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl<T> BitOrAssign<T> for Oisize
    where
        isize: BitOr<T, Output = isize>,
    {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitor(rhs))
        }
    }
    impl BitOrAssign for Oisize {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOrAssign<&Oisize> for Oisize {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOr<Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitor(self, rhs: Oisize) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitor(self, rhs: Oisize) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitor(self, rhs: Oisize) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitor(self, rhs: &Oisize) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitor(self, rhs: &Oisize) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitor(self, rhs: &Oisize) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitor(self, rhs: &mut Oisize) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitor(self, rhs: &mut Oisize) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitor(self, rhs: &mut Oisize) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitor(self, rhs: isize) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitor(self, rhs: isize) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitor(self, rhs: isize) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<&isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitor(self, rhs: &isize) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitor(self, rhs: &isize) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitor(self, rhs: &isize) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitor(self, rhs: &mut isize) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitor(self, rhs: &mut isize) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitor(self, rhs: &mut isize) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl<T> BitXorAssign<T> for Oisize
    where
        isize: BitXor<T, Output = isize>,
    {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitxor(rhs))
        }
    }
    impl BitXorAssign for Oisize {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXorAssign<&Oisize> for Oisize {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXor<Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitxor(self, rhs: Oisize) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitxor(self, rhs: Oisize) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitxor(self, rhs: Oisize) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitxor(self, rhs: &Oisize) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitxor(self, rhs: &Oisize) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitxor(self, rhs: &Oisize) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Oisize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Oisize) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Oisize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Oisize) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Oisize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Oisize) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitxor(self, rhs: isize) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitxor(self, rhs: isize) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitxor(self, rhs: isize) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<&isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitxor(self, rhs: &isize) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitxor(self, rhs: &isize) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitxor(self, rhs: &isize) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut isize> for Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitxor(self, rhs: &mut isize) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut isize> for &Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitxor(self, rhs: &mut isize) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut isize> for &mut Oisize {
        type Output = isize;
        #[inline(always)]
        fn bitxor(self, rhs: &mut isize) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl std::cmp::PartialEq for Oisize {
        fn eq(&self, rhs: &Self) -> bool {
            self.value() == rhs.value()
        }
        fn ne(&self, rhs: &Self) -> bool {
            self.value() != rhs.value()
        }
    }
    impl std::cmp::Eq for Oisize {}
    impl std::cmp::PartialEq<isize> for Oisize {
        fn eq(&self, rhs: &isize) -> bool {
            self.value() == *rhs
        }
    }
    impl std::cmp::PartialEq<Oisize> for isize {
        fn eq(&self, rhs: &Oisize) -> bool {
            *self == rhs.value()
        }
    }
    impl std::cmp::PartialOrd for Oisize {
        fn partial_cmp(&self, rhs: &Self) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Self) -> bool {
            self.value() < rhs.value()
        }
        fn le(&self, rhs: &Self) -> bool {
            self.value() <= rhs.value()
        }
        fn gt(&self, rhs: &Self) -> bool {
            self.value() > rhs.value()
        }
        fn ge(&self, rhs: &Self) -> bool {
            self.value() >= rhs.value()
        }
    }
    impl std::cmp::PartialOrd<isize> for Oisize {
        fn partial_cmp(&self, rhs: &isize) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(rhs)
        }
        fn lt(&self, rhs: &isize) -> bool {
            self.value() < *rhs
        }
        fn le(&self, rhs: &isize) -> bool {
            self.value() <= *rhs
        }
        fn gt(&self, rhs: &isize) -> bool {
            self.value() > *rhs
        }
        fn ge(&self, rhs: &isize) -> bool {
            self.value() >= *rhs
        }
    }
    impl std::cmp::PartialOrd<Oisize> for isize {
        fn partial_cmp(&self, rhs: &Oisize) -> Option<std::cmp::Ordering> {
            self.partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Oisize) -> bool {
            *self < rhs.value()
        }
        fn le(&self, rhs: &Oisize) -> bool {
            *self <= rhs.value()
        }
        fn gt(&self, rhs: &Oisize) -> bool {
            *self > rhs.value()
        }
        fn ge(&self, rhs: &Oisize) -> bool {
            *self >= rhs.value()
        }
    }
    impl std::cmp::Ord for Oisize {
        fn cmp(&self, rhs: &Self) -> std::cmp::Ordering {
            self.value().cmp(&rhs.value())
        }
    }
}
pub use oeisize::{Oisize, Eisize};
pub mod oeu8 {
    use std::ops::*;
    use crate::custom_ops::{CustomInitialize, CustomAssign};
    static MAGIC: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(
        (7895123i128 | (7895123i128 << 60)) as usize,
    );
    ///Eu8 is the basic storage unit of Ou8
    /// it would prevent Cheat Engine from figure out what is changed, thus stop Cheat Engine
    /// modify the value.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub enum Eu8 {
        SS(u8, u8),
        SC(u8, Ou8),
        CS(Ou8, u8),
        CC(Ou8, Ou8),
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Eu8 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            match self {
                Self::SS(__self_0, __self_1) => {
                    Eu8::SS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    Eu8::SC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    Eu8::CS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    Eu8::CC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Eu8 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            match self {
                Self::SS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SC",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CC",
                        __self_0,
                        &__self_1,
                    )
                }
            }
        }
    }
    ///Ou8 is the obfuscate version of u8
    /// it acts quite like the original primitive type, but will prevent most Cheat Engine user
    /// from modifying it unless they are very familar with both Rust program and your code.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub struct Ou8 {
        pub status: u8,
        pub val: Box<Eu8>,
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Ou8 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            Ou8 {
                status: ::core::clone::Clone::clone(&self.status),
                val: ::core::clone::Clone::clone(&self.val),
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Ou8 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(
                f,
                "Ou8 status val",
                &self.status,
                &&self.val,
            )
        }
    }
    impl Eu8 {
        fn _magic() -> u8 {
            let a = ();
            &a as *const () as u8
        }
        fn magic() -> u8 {
            use std::sync::atomic::Ordering::Relaxed;
            let c = MAGIC.load(Relaxed);
            let next = c.wrapping_mul(c.wrapping_add(1)).wrapping_mul(6).wrapping_add(1);
            let next = if next == c { Self::_magic() as usize } else { next };
            MAGIC.store(next, Relaxed);
            c as u8
        }
        #[inline(always)]
        fn new_basic(val: u8) -> Self {
            let m = Self::magic().wrapping_mul(val);
            Self::SS(m, val ^ m)
        }
        #[inline(always)]
        fn new_sc(val: u8, c2: Ou8) -> Self {
            Self::SC(val ^ c2.value(), c2)
        }
        #[inline(always)]
        fn new_cs(mut val: u8, c1: Ou8) -> Self {
            val ^= c1.value();
            Self::CS(c1, val)
        }
        #[inline(always)]
        fn new_cc(c1: Ou8, c2: Ou8) -> Self {
            Self::CC(c1, c2)
        }
        #[inline(always)]
        fn value(&self) -> u8 {
            match self {
                Self::SS(a, b) => a ^ b,
                Self::SC(a, b) => a ^ b.value(),
                Self::CS(a, b) => a.value() ^ b,
                Self::CC(a, b) => a.value() ^ b.value(),
            }
        }
    }
    impl Ou8 {
        pub const MAGIC: u8 = (7895123i128 | (7895123i128 << 60)) as u8;
        #[inline(always)]
        pub fn new_basic(val: u8) -> Self {
            let m = Eu8::magic() ^ val;
            Self {
                status: m ^ val,
                val: Box::new(Eu8::new_basic(val)),
            }
        }
        #[inline(always)]
        pub fn new_cs(val: u8, c1: Self) -> Self {
            let m = Eu8::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Eu8::new_cs(val, c1)),
            }
        }
        #[inline(always)]
        pub fn new_sc(val: u8, c2: Self) -> Self {
            let m = Eu8::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Eu8::new_sc(val, c2)),
            }
        }
        #[inline(always)]
        pub fn new(val: u8) -> Self {
            let m = Eu8::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Eu8::new_cc(Self::new_basic(val ^ m), Self::new_basic(m))),
            }
        }
        #[inline(always)]
        pub fn new_cssc(val: u8) -> Self {
            let m = Eu8::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(
                    Eu8::new_cc(
                        Self::new_cs(val ^ m, Self::new_basic(m ^ val ^ Self::MAGIC)),
                        Self::new_sc(m, Self::new_basic(val ^ Self::MAGIC)),
                    ),
                ),
            }
        }
        #[inline(always)]
        pub fn from_raw(tuple: (u8, Eu8)) -> Self {
            Self {
                status: tuple.0,
                val: Box::new(tuple.1),
            }
        }
        #[inline(always)]
        pub fn into_raw(self) -> (u8, Eu8) {
            (self.status, *self.val)
        }
        #[inline(always)]
        pub fn value(&self) -> u8 {
            self.val.value()
        }
        pub fn assign(&mut self, mut val: u8) {
            if self.status & 31 == 0 {
                let tmp = 3511 as u8 + self.value().wrapping_mul(Self::MAGIC);
                self.status += tmp & (-32i128) as u8;
                val ^= self.value() ^ tmp;
                match *self.val {
                    Eu8::SS(ref mut a, ref mut b) => {
                        *a ^= val;
                        *b ^= tmp;
                    }
                    Eu8::SC(ref mut a, ref mut b) | Eu8::CS(ref mut b, ref mut a) => {
                        *a ^= val;
                        b.assign(tmp ^ b.value())
                    }
                    Eu8::CC(ref mut a, ref mut b) => {
                        a.assign(val ^ a.value());
                        b.assign(tmp ^ b.value())
                    }
                }
            } else {
                val ^= self.value();
                if self.status & 32 == 0 {
                    match *self.val {
                        Eu8::SS(ref mut a, _) | Eu8::SC(ref mut a, _) => *a ^= val,
                        Eu8::CS(ref mut a, _) | Eu8::CC(ref mut a, _) => {
                            a.assign(val ^ a.value())
                        }
                    }
                } else {
                    match *self.val {
                        Eu8::SS(_, ref mut a) | Eu8::CS(_, ref mut a) => *a ^= val,
                        Eu8::SC(_, ref mut a) | Eu8::CC(_, ref mut a) => {
                            a.assign(val ^ a.value())
                        }
                    }
                }
            }
            self.status += Self::MAGIC;
        }
    }
    impl std::fmt::Display for Ou8 {
        #[inline(always)]
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
            self.value().fmt(f)
        }
    }
    impl CustomAssign<u8> for Ou8 {
        #[inline(always)]
        fn custom_assign(&mut self, rhs: u8) {
            self.assign(rhs);
        }
    }
    impl CustomInitialize<u8> for Ou8 {
        #[inline(always)]
        fn custom_initialize(rhs: u8) -> Self {
            Self::new(rhs)
        }
    }
    default impl<T: Into<u8>> CustomAssign<T> for Ou8 {
        #[inline(always)]
        default fn custom_assign(&mut self, rhs: T) {
            self.assign(rhs.into());
        }
    }
    default impl<T: Into<u8>> CustomInitialize<T> for Ou8 {
        #[inline(always)]
        default fn custom_initialize(rhs: T) -> Self {
            Self::new(rhs.into())
        }
    }
    impl<T> AddAssign<T> for Ou8
    where
        u8: Add<T, Output = u8>,
    {
        #[inline(always)]
        fn add_assign(&mut self, rhs: T) {
            self.assign(self.value().add(rhs))
        }
    }
    impl AddAssign for Ou8 {
        #[inline(always)]
        fn add_assign(&mut self, rhs: Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl AddAssign<&Ou8> for Ou8 {
        #[inline(always)]
        fn add_assign(&mut self, rhs: &Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl Add<Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn add(self, rhs: Ou8) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn add(self, rhs: Ou8) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn add(self, rhs: Ou8) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn add(self, rhs: &Ou8) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn add(self, rhs: &Ou8) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn add(self, rhs: &Ou8) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn add(self, rhs: &mut Ou8) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn add(self, rhs: &mut Ou8) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn add(self, rhs: &mut Ou8) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn add(self, rhs: u8) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn add(self, rhs: u8) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn add(self, rhs: u8) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<&u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn add(self, rhs: &u8) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn add(self, rhs: &u8) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn add(self, rhs: &u8) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn add(self, rhs: &mut u8) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn add(self, rhs: &mut u8) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn add(self, rhs: &mut u8) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl<T> SubAssign<T> for Ou8
    where
        u8: Sub<T, Output = u8>,
    {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: T) {
            self.assign(self.value().sub(rhs))
        }
    }
    impl SubAssign for Ou8 {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl SubAssign<&Ou8> for Ou8 {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: &Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl Sub<Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn sub(self, rhs: Ou8) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn sub(self, rhs: Ou8) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn sub(self, rhs: Ou8) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn sub(self, rhs: &Ou8) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn sub(self, rhs: &Ou8) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn sub(self, rhs: &Ou8) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn sub(self, rhs: &mut Ou8) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn sub(self, rhs: &mut Ou8) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn sub(self, rhs: &mut Ou8) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn sub(self, rhs: u8) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn sub(self, rhs: u8) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn sub(self, rhs: u8) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<&u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn sub(self, rhs: &u8) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn sub(self, rhs: &u8) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn sub(self, rhs: &u8) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn sub(self, rhs: &mut u8) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn sub(self, rhs: &mut u8) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn sub(self, rhs: &mut u8) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl<T> MulAssign<T> for Ou8
    where
        u8: Mul<T, Output = u8>,
    {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: T) {
            self.assign(self.value().mul(rhs))
        }
    }
    impl MulAssign for Ou8 {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl MulAssign<&Ou8> for Ou8 {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: &Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl Mul<Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn mul(self, rhs: Ou8) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn mul(self, rhs: Ou8) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn mul(self, rhs: Ou8) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn mul(self, rhs: &Ou8) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn mul(self, rhs: &Ou8) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn mul(self, rhs: &Ou8) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn mul(self, rhs: &mut Ou8) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn mul(self, rhs: &mut Ou8) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn mul(self, rhs: &mut Ou8) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn mul(self, rhs: u8) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn mul(self, rhs: u8) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn mul(self, rhs: u8) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<&u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn mul(self, rhs: &u8) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn mul(self, rhs: &u8) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn mul(self, rhs: &u8) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn mul(self, rhs: &mut u8) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn mul(self, rhs: &mut u8) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn mul(self, rhs: &mut u8) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl<T> DivAssign<T> for Ou8
    where
        u8: Div<T, Output = u8>,
    {
        #[inline(always)]
        fn div_assign(&mut self, rhs: T) {
            self.assign(self.value().div(rhs))
        }
    }
    impl DivAssign for Ou8 {
        #[inline(always)]
        fn div_assign(&mut self, rhs: Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl DivAssign<&Ou8> for Ou8 {
        #[inline(always)]
        fn div_assign(&mut self, rhs: &Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl Div<Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn div(self, rhs: Ou8) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn div(self, rhs: Ou8) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn div(self, rhs: Ou8) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn div(self, rhs: &Ou8) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn div(self, rhs: &Ou8) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn div(self, rhs: &Ou8) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn div(self, rhs: &mut Ou8) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn div(self, rhs: &mut Ou8) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn div(self, rhs: &mut Ou8) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn div(self, rhs: u8) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn div(self, rhs: u8) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn div(self, rhs: u8) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<&u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn div(self, rhs: &u8) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn div(self, rhs: &u8) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn div(self, rhs: &u8) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn div(self, rhs: &mut u8) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn div(self, rhs: &mut u8) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn div(self, rhs: &mut u8) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl<T> RemAssign<T> for Ou8
    where
        u8: Rem<T, Output = u8>,
    {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: T) {
            self.assign(self.value().rem(rhs))
        }
    }
    impl RemAssign for Ou8 {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl RemAssign<&Ou8> for Ou8 {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: &Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl Rem<Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn rem(self, rhs: Ou8) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn rem(self, rhs: Ou8) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn rem(self, rhs: Ou8) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn rem(self, rhs: &Ou8) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn rem(self, rhs: &Ou8) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn rem(self, rhs: &Ou8) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn rem(self, rhs: &mut Ou8) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn rem(self, rhs: &mut Ou8) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn rem(self, rhs: &mut Ou8) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn rem(self, rhs: u8) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn rem(self, rhs: u8) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn rem(self, rhs: u8) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<&u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn rem(self, rhs: &u8) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn rem(self, rhs: &u8) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn rem(self, rhs: &u8) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn rem(self, rhs: &mut u8) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn rem(self, rhs: &mut u8) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn rem(self, rhs: &mut u8) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl<T> ShlAssign<T> for Ou8
    where
        u8: Shl<T, Output = u8>,
    {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: T) {
            self.assign(self.value().shl(rhs))
        }
    }
    impl ShlAssign for Ou8 {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl ShlAssign<&Ou8> for Ou8 {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl Shl<Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shl(self, rhs: Ou8) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shl(self, rhs: Ou8) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shl(self, rhs: Ou8) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shl(self, rhs: &Ou8) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shl(self, rhs: &Ou8) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shl(self, rhs: &Ou8) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shl(self, rhs: &mut Ou8) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shl(self, rhs: &mut Ou8) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shl(self, rhs: &mut Ou8) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shl(self, rhs: u8) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shl(self, rhs: u8) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shl(self, rhs: u8) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<&u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shl(self, rhs: &u8) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shl(self, rhs: &u8) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shl(self, rhs: &u8) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shl(self, rhs: &mut u8) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shl(self, rhs: &mut u8) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shl(self, rhs: &mut u8) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl<T> ShrAssign<T> for Ou8
    where
        u8: Shr<T, Output = u8>,
    {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: T) {
            self.assign(self.value().shr(rhs))
        }
    }
    impl ShrAssign for Ou8 {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl ShrAssign<&Ou8> for Ou8 {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl Shr<Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shr(self, rhs: Ou8) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shr(self, rhs: Ou8) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shr(self, rhs: Ou8) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shr(self, rhs: &Ou8) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shr(self, rhs: &Ou8) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shr(self, rhs: &Ou8) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shr(self, rhs: &mut Ou8) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shr(self, rhs: &mut Ou8) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shr(self, rhs: &mut Ou8) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shr(self, rhs: u8) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shr(self, rhs: u8) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shr(self, rhs: u8) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<&u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shr(self, rhs: &u8) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shr(self, rhs: &u8) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shr(self, rhs: &u8) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shr(self, rhs: &mut u8) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shr(self, rhs: &mut u8) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn shr(self, rhs: &mut u8) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl<T> BitAndAssign<T> for Ou8
    where
        u8: BitAnd<T, Output = u8>,
    {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: T) {
            self.assign(self.value().bitand(rhs))
        }
    }
    impl BitAndAssign for Ou8 {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAndAssign<&Ou8> for Ou8 {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAnd<Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitand(self, rhs: Ou8) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitand(self, rhs: Ou8) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitand(self, rhs: Ou8) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitand(self, rhs: &Ou8) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitand(self, rhs: &Ou8) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitand(self, rhs: &Ou8) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitand(self, rhs: &mut Ou8) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitand(self, rhs: &mut Ou8) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitand(self, rhs: &mut Ou8) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitand(self, rhs: u8) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitand(self, rhs: u8) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitand(self, rhs: u8) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<&u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitand(self, rhs: &u8) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitand(self, rhs: &u8) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitand(self, rhs: &u8) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitand(self, rhs: &mut u8) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitand(self, rhs: &mut u8) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitand(self, rhs: &mut u8) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl<T> BitOrAssign<T> for Ou8
    where
        u8: BitOr<T, Output = u8>,
    {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitor(rhs))
        }
    }
    impl BitOrAssign for Ou8 {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOrAssign<&Ou8> for Ou8 {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOr<Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitor(self, rhs: Ou8) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitor(self, rhs: Ou8) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitor(self, rhs: Ou8) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitor(self, rhs: &Ou8) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitor(self, rhs: &Ou8) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitor(self, rhs: &Ou8) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitor(self, rhs: &mut Ou8) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitor(self, rhs: &mut Ou8) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitor(self, rhs: &mut Ou8) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitor(self, rhs: u8) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitor(self, rhs: u8) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitor(self, rhs: u8) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<&u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitor(self, rhs: &u8) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitor(self, rhs: &u8) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitor(self, rhs: &u8) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitor(self, rhs: &mut u8) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitor(self, rhs: &mut u8) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitor(self, rhs: &mut u8) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl<T> BitXorAssign<T> for Ou8
    where
        u8: BitXor<T, Output = u8>,
    {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitxor(rhs))
        }
    }
    impl BitXorAssign for Ou8 {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXorAssign<&Ou8> for Ou8 {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXor<Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitxor(self, rhs: Ou8) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitxor(self, rhs: Ou8) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitxor(self, rhs: Ou8) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitxor(self, rhs: &Ou8) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitxor(self, rhs: &Ou8) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitxor(self, rhs: &Ou8) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Ou8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Ou8) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Ou8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Ou8) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Ou8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Ou8) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitxor(self, rhs: u8) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitxor(self, rhs: u8) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitxor(self, rhs: u8) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<&u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitxor(self, rhs: &u8) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitxor(self, rhs: &u8) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitxor(self, rhs: &u8) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut u8> for Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitxor(self, rhs: &mut u8) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut u8> for &Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitxor(self, rhs: &mut u8) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut u8> for &mut Ou8 {
        type Output = u8;
        #[inline(always)]
        fn bitxor(self, rhs: &mut u8) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl std::cmp::PartialEq for Ou8 {
        fn eq(&self, rhs: &Self) -> bool {
            self.value() == rhs.value()
        }
        fn ne(&self, rhs: &Self) -> bool {
            self.value() != rhs.value()
        }
    }
    impl std::cmp::Eq for Ou8 {}
    impl std::cmp::PartialEq<u8> for Ou8 {
        fn eq(&self, rhs: &u8) -> bool {
            self.value() == *rhs
        }
    }
    impl std::cmp::PartialEq<Ou8> for u8 {
        fn eq(&self, rhs: &Ou8) -> bool {
            *self == rhs.value()
        }
    }
    impl std::cmp::PartialOrd for Ou8 {
        fn partial_cmp(&self, rhs: &Self) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Self) -> bool {
            self.value() < rhs.value()
        }
        fn le(&self, rhs: &Self) -> bool {
            self.value() <= rhs.value()
        }
        fn gt(&self, rhs: &Self) -> bool {
            self.value() > rhs.value()
        }
        fn ge(&self, rhs: &Self) -> bool {
            self.value() >= rhs.value()
        }
    }
    impl std::cmp::PartialOrd<u8> for Ou8 {
        fn partial_cmp(&self, rhs: &u8) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(rhs)
        }
        fn lt(&self, rhs: &u8) -> bool {
            self.value() < *rhs
        }
        fn le(&self, rhs: &u8) -> bool {
            self.value() <= *rhs
        }
        fn gt(&self, rhs: &u8) -> bool {
            self.value() > *rhs
        }
        fn ge(&self, rhs: &u8) -> bool {
            self.value() >= *rhs
        }
    }
    impl std::cmp::PartialOrd<Ou8> for u8 {
        fn partial_cmp(&self, rhs: &Ou8) -> Option<std::cmp::Ordering> {
            self.partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Ou8) -> bool {
            *self < rhs.value()
        }
        fn le(&self, rhs: &Ou8) -> bool {
            *self <= rhs.value()
        }
        fn gt(&self, rhs: &Ou8) -> bool {
            *self > rhs.value()
        }
        fn ge(&self, rhs: &Ou8) -> bool {
            *self >= rhs.value()
        }
    }
    impl std::cmp::Ord for Ou8 {
        fn cmp(&self, rhs: &Self) -> std::cmp::Ordering {
            self.value().cmp(&rhs.value())
        }
    }
}
pub use oeu8::{Ou8, Eu8};
pub mod oeu16 {
    use std::ops::*;
    use crate::custom_ops::{CustomInitialize, CustomAssign};
    static MAGIC: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(
        (7895123i128 | (7895123i128 << 60)) as usize,
    );
    ///Eu16 is the basic storage unit of Ou16
    /// it would prevent Cheat Engine from figure out what is changed, thus stop Cheat Engine
    /// modify the value.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub enum Eu16 {
        SS(u16, u16),
        SC(u16, Ou16),
        CS(Ou16, u16),
        CC(Ou16, Ou16),
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Eu16 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            match self {
                Self::SS(__self_0, __self_1) => {
                    Eu16::SS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    Eu16::SC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    Eu16::CS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    Eu16::CC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Eu16 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            match self {
                Self::SS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SC",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CC",
                        __self_0,
                        &__self_1,
                    )
                }
            }
        }
    }
    ///Ou16 is the obfuscate version of u16
    /// it acts quite like the original primitive type, but will prevent most Cheat Engine user
    /// from modifying it unless they are very familar with both Rust program and your code.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub struct Ou16 {
        pub status: u16,
        pub val: Box<Eu16>,
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Ou16 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            Ou16 {
                status: ::core::clone::Clone::clone(&self.status),
                val: ::core::clone::Clone::clone(&self.val),
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Ou16 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(
                f,
                "Ou16 status val",
                &self.status,
                &&self.val,
            )
        }
    }
    impl Eu16 {
        fn _magic() -> u16 {
            let a = ();
            &a as *const () as u16
        }
        fn magic() -> u16 {
            use std::sync::atomic::Ordering::Relaxed;
            let c = MAGIC.load(Relaxed);
            let next = c.wrapping_mul(c.wrapping_add(1)).wrapping_mul(6).wrapping_add(1);
            let next = if next == c { Self::_magic() as usize } else { next };
            MAGIC.store(next, Relaxed);
            c as u16
        }
        #[inline(always)]
        fn new_basic(val: u16) -> Self {
            let m = Self::magic().wrapping_mul(val);
            Self::SS(m, val ^ m)
        }
        #[inline(always)]
        fn new_sc(val: u16, c2: Ou16) -> Self {
            Self::SC(val ^ c2.value(), c2)
        }
        #[inline(always)]
        fn new_cs(mut val: u16, c1: Ou16) -> Self {
            val ^= c1.value();
            Self::CS(c1, val)
        }
        #[inline(always)]
        fn new_cc(c1: Ou16, c2: Ou16) -> Self {
            Self::CC(c1, c2)
        }
        #[inline(always)]
        fn value(&self) -> u16 {
            match self {
                Self::SS(a, b) => a ^ b,
                Self::SC(a, b) => a ^ b.value(),
                Self::CS(a, b) => a.value() ^ b,
                Self::CC(a, b) => a.value() ^ b.value(),
            }
        }
    }
    impl Ou16 {
        pub const MAGIC: u16 = (7895123i128 | (7895123i128 << 60)) as u16;
        #[inline(always)]
        pub fn new_basic(val: u16) -> Self {
            let m = Eu16::magic() ^ val;
            Self {
                status: m ^ val,
                val: Box::new(Eu16::new_basic(val)),
            }
        }
        #[inline(always)]
        pub fn new_cs(val: u16, c1: Self) -> Self {
            let m = Eu16::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Eu16::new_cs(val, c1)),
            }
        }
        #[inline(always)]
        pub fn new_sc(val: u16, c2: Self) -> Self {
            let m = Eu16::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Eu16::new_sc(val, c2)),
            }
        }
        #[inline(always)]
        pub fn new(val: u16) -> Self {
            let m = Eu16::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Eu16::new_cc(Self::new_basic(val ^ m), Self::new_basic(m))),
            }
        }
        #[inline(always)]
        pub fn new_cssc(val: u16) -> Self {
            let m = Eu16::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(
                    Eu16::new_cc(
                        Self::new_cs(val ^ m, Self::new_basic(m ^ val ^ Self::MAGIC)),
                        Self::new_sc(m, Self::new_basic(val ^ Self::MAGIC)),
                    ),
                ),
            }
        }
        #[inline(always)]
        pub fn from_raw(tuple: (u16, Eu16)) -> Self {
            Self {
                status: tuple.0,
                val: Box::new(tuple.1),
            }
        }
        #[inline(always)]
        pub fn into_raw(self) -> (u16, Eu16) {
            (self.status, *self.val)
        }
        #[inline(always)]
        pub fn value(&self) -> u16 {
            self.val.value()
        }
        pub fn assign(&mut self, mut val: u16) {
            if self.status & 31 == 0 {
                let tmp = 3511 as u16 + self.value().wrapping_mul(Self::MAGIC);
                self.status += tmp & (-32i128) as u16;
                val ^= self.value() ^ tmp;
                match *self.val {
                    Eu16::SS(ref mut a, ref mut b) => {
                        *a ^= val;
                        *b ^= tmp;
                    }
                    Eu16::SC(ref mut a, ref mut b) | Eu16::CS(ref mut b, ref mut a) => {
                        *a ^= val;
                        b.assign(tmp ^ b.value())
                    }
                    Eu16::CC(ref mut a, ref mut b) => {
                        a.assign(val ^ a.value());
                        b.assign(tmp ^ b.value())
                    }
                }
            } else {
                val ^= self.value();
                if self.status & 32 == 0 {
                    match *self.val {
                        Eu16::SS(ref mut a, _) | Eu16::SC(ref mut a, _) => *a ^= val,
                        Eu16::CS(ref mut a, _) | Eu16::CC(ref mut a, _) => {
                            a.assign(val ^ a.value())
                        }
                    }
                } else {
                    match *self.val {
                        Eu16::SS(_, ref mut a) | Eu16::CS(_, ref mut a) => *a ^= val,
                        Eu16::SC(_, ref mut a) | Eu16::CC(_, ref mut a) => {
                            a.assign(val ^ a.value())
                        }
                    }
                }
            }
            self.status += Self::MAGIC;
        }
    }
    impl std::fmt::Display for Ou16 {
        #[inline(always)]
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
            self.value().fmt(f)
        }
    }
    impl CustomAssign<u16> for Ou16 {
        #[inline(always)]
        fn custom_assign(&mut self, rhs: u16) {
            self.assign(rhs);
        }
    }
    impl CustomInitialize<u16> for Ou16 {
        #[inline(always)]
        fn custom_initialize(rhs: u16) -> Self {
            Self::new(rhs)
        }
    }
    default impl<T: Into<u16>> CustomAssign<T> for Ou16 {
        #[inline(always)]
        default fn custom_assign(&mut self, rhs: T) {
            self.assign(rhs.into());
        }
    }
    default impl<T: Into<u16>> CustomInitialize<T> for Ou16 {
        #[inline(always)]
        default fn custom_initialize(rhs: T) -> Self {
            Self::new(rhs.into())
        }
    }
    impl<T> AddAssign<T> for Ou16
    where
        u16: Add<T, Output = u16>,
    {
        #[inline(always)]
        fn add_assign(&mut self, rhs: T) {
            self.assign(self.value().add(rhs))
        }
    }
    impl AddAssign for Ou16 {
        #[inline(always)]
        fn add_assign(&mut self, rhs: Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl AddAssign<&Ou16> for Ou16 {
        #[inline(always)]
        fn add_assign(&mut self, rhs: &Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl Add<Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn add(self, rhs: Ou16) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn add(self, rhs: Ou16) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn add(self, rhs: Ou16) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn add(self, rhs: &Ou16) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn add(self, rhs: &Ou16) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn add(self, rhs: &Ou16) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn add(self, rhs: &mut Ou16) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn add(self, rhs: &mut Ou16) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn add(self, rhs: &mut Ou16) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn add(self, rhs: u16) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn add(self, rhs: u16) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn add(self, rhs: u16) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<&u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn add(self, rhs: &u16) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn add(self, rhs: &u16) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn add(self, rhs: &u16) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn add(self, rhs: &mut u16) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn add(self, rhs: &mut u16) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn add(self, rhs: &mut u16) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl<T> SubAssign<T> for Ou16
    where
        u16: Sub<T, Output = u16>,
    {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: T) {
            self.assign(self.value().sub(rhs))
        }
    }
    impl SubAssign for Ou16 {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl SubAssign<&Ou16> for Ou16 {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: &Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl Sub<Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn sub(self, rhs: Ou16) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn sub(self, rhs: Ou16) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn sub(self, rhs: Ou16) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn sub(self, rhs: &Ou16) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn sub(self, rhs: &Ou16) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn sub(self, rhs: &Ou16) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn sub(self, rhs: &mut Ou16) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn sub(self, rhs: &mut Ou16) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn sub(self, rhs: &mut Ou16) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn sub(self, rhs: u16) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn sub(self, rhs: u16) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn sub(self, rhs: u16) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<&u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn sub(self, rhs: &u16) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn sub(self, rhs: &u16) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn sub(self, rhs: &u16) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn sub(self, rhs: &mut u16) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn sub(self, rhs: &mut u16) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn sub(self, rhs: &mut u16) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl<T> MulAssign<T> for Ou16
    where
        u16: Mul<T, Output = u16>,
    {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: T) {
            self.assign(self.value().mul(rhs))
        }
    }
    impl MulAssign for Ou16 {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl MulAssign<&Ou16> for Ou16 {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: &Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl Mul<Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn mul(self, rhs: Ou16) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn mul(self, rhs: Ou16) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn mul(self, rhs: Ou16) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn mul(self, rhs: &Ou16) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn mul(self, rhs: &Ou16) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn mul(self, rhs: &Ou16) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn mul(self, rhs: &mut Ou16) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn mul(self, rhs: &mut Ou16) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn mul(self, rhs: &mut Ou16) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn mul(self, rhs: u16) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn mul(self, rhs: u16) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn mul(self, rhs: u16) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<&u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn mul(self, rhs: &u16) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn mul(self, rhs: &u16) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn mul(self, rhs: &u16) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn mul(self, rhs: &mut u16) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn mul(self, rhs: &mut u16) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn mul(self, rhs: &mut u16) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl<T> DivAssign<T> for Ou16
    where
        u16: Div<T, Output = u16>,
    {
        #[inline(always)]
        fn div_assign(&mut self, rhs: T) {
            self.assign(self.value().div(rhs))
        }
    }
    impl DivAssign for Ou16 {
        #[inline(always)]
        fn div_assign(&mut self, rhs: Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl DivAssign<&Ou16> for Ou16 {
        #[inline(always)]
        fn div_assign(&mut self, rhs: &Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl Div<Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn div(self, rhs: Ou16) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn div(self, rhs: Ou16) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn div(self, rhs: Ou16) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn div(self, rhs: &Ou16) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn div(self, rhs: &Ou16) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn div(self, rhs: &Ou16) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn div(self, rhs: &mut Ou16) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn div(self, rhs: &mut Ou16) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn div(self, rhs: &mut Ou16) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn div(self, rhs: u16) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn div(self, rhs: u16) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn div(self, rhs: u16) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<&u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn div(self, rhs: &u16) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn div(self, rhs: &u16) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn div(self, rhs: &u16) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn div(self, rhs: &mut u16) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn div(self, rhs: &mut u16) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn div(self, rhs: &mut u16) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl<T> RemAssign<T> for Ou16
    where
        u16: Rem<T, Output = u16>,
    {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: T) {
            self.assign(self.value().rem(rhs))
        }
    }
    impl RemAssign for Ou16 {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl RemAssign<&Ou16> for Ou16 {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: &Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl Rem<Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn rem(self, rhs: Ou16) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn rem(self, rhs: Ou16) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn rem(self, rhs: Ou16) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn rem(self, rhs: &Ou16) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn rem(self, rhs: &Ou16) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn rem(self, rhs: &Ou16) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn rem(self, rhs: &mut Ou16) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn rem(self, rhs: &mut Ou16) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn rem(self, rhs: &mut Ou16) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn rem(self, rhs: u16) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn rem(self, rhs: u16) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn rem(self, rhs: u16) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<&u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn rem(self, rhs: &u16) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn rem(self, rhs: &u16) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn rem(self, rhs: &u16) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn rem(self, rhs: &mut u16) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn rem(self, rhs: &mut u16) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn rem(self, rhs: &mut u16) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl<T> ShlAssign<T> for Ou16
    where
        u16: Shl<T, Output = u16>,
    {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: T) {
            self.assign(self.value().shl(rhs))
        }
    }
    impl ShlAssign for Ou16 {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl ShlAssign<&Ou16> for Ou16 {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl Shl<Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shl(self, rhs: Ou16) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shl(self, rhs: Ou16) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shl(self, rhs: Ou16) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shl(self, rhs: &Ou16) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shl(self, rhs: &Ou16) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shl(self, rhs: &Ou16) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shl(self, rhs: &mut Ou16) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shl(self, rhs: &mut Ou16) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shl(self, rhs: &mut Ou16) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shl(self, rhs: u16) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shl(self, rhs: u16) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shl(self, rhs: u16) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<&u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shl(self, rhs: &u16) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shl(self, rhs: &u16) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shl(self, rhs: &u16) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shl(self, rhs: &mut u16) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shl(self, rhs: &mut u16) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shl(self, rhs: &mut u16) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl<T> ShrAssign<T> for Ou16
    where
        u16: Shr<T, Output = u16>,
    {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: T) {
            self.assign(self.value().shr(rhs))
        }
    }
    impl ShrAssign for Ou16 {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl ShrAssign<&Ou16> for Ou16 {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl Shr<Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shr(self, rhs: Ou16) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shr(self, rhs: Ou16) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shr(self, rhs: Ou16) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shr(self, rhs: &Ou16) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shr(self, rhs: &Ou16) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shr(self, rhs: &Ou16) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shr(self, rhs: &mut Ou16) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shr(self, rhs: &mut Ou16) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shr(self, rhs: &mut Ou16) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shr(self, rhs: u16) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shr(self, rhs: u16) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shr(self, rhs: u16) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<&u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shr(self, rhs: &u16) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shr(self, rhs: &u16) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shr(self, rhs: &u16) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shr(self, rhs: &mut u16) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shr(self, rhs: &mut u16) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn shr(self, rhs: &mut u16) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl<T> BitAndAssign<T> for Ou16
    where
        u16: BitAnd<T, Output = u16>,
    {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: T) {
            self.assign(self.value().bitand(rhs))
        }
    }
    impl BitAndAssign for Ou16 {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAndAssign<&Ou16> for Ou16 {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAnd<Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitand(self, rhs: Ou16) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitand(self, rhs: Ou16) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitand(self, rhs: Ou16) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitand(self, rhs: &Ou16) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitand(self, rhs: &Ou16) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitand(self, rhs: &Ou16) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitand(self, rhs: &mut Ou16) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitand(self, rhs: &mut Ou16) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitand(self, rhs: &mut Ou16) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitand(self, rhs: u16) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitand(self, rhs: u16) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitand(self, rhs: u16) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<&u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitand(self, rhs: &u16) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitand(self, rhs: &u16) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitand(self, rhs: &u16) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitand(self, rhs: &mut u16) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitand(self, rhs: &mut u16) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitand(self, rhs: &mut u16) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl<T> BitOrAssign<T> for Ou16
    where
        u16: BitOr<T, Output = u16>,
    {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitor(rhs))
        }
    }
    impl BitOrAssign for Ou16 {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOrAssign<&Ou16> for Ou16 {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOr<Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitor(self, rhs: Ou16) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitor(self, rhs: Ou16) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitor(self, rhs: Ou16) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitor(self, rhs: &Ou16) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitor(self, rhs: &Ou16) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitor(self, rhs: &Ou16) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitor(self, rhs: &mut Ou16) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitor(self, rhs: &mut Ou16) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitor(self, rhs: &mut Ou16) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitor(self, rhs: u16) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitor(self, rhs: u16) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitor(self, rhs: u16) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<&u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitor(self, rhs: &u16) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitor(self, rhs: &u16) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitor(self, rhs: &u16) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitor(self, rhs: &mut u16) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitor(self, rhs: &mut u16) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitor(self, rhs: &mut u16) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl<T> BitXorAssign<T> for Ou16
    where
        u16: BitXor<T, Output = u16>,
    {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitxor(rhs))
        }
    }
    impl BitXorAssign for Ou16 {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXorAssign<&Ou16> for Ou16 {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXor<Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitxor(self, rhs: Ou16) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitxor(self, rhs: Ou16) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitxor(self, rhs: Ou16) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitxor(self, rhs: &Ou16) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitxor(self, rhs: &Ou16) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitxor(self, rhs: &Ou16) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Ou16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Ou16) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Ou16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Ou16) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Ou16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Ou16) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitxor(self, rhs: u16) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitxor(self, rhs: u16) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitxor(self, rhs: u16) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<&u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitxor(self, rhs: &u16) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitxor(self, rhs: &u16) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitxor(self, rhs: &u16) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut u16> for Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitxor(self, rhs: &mut u16) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut u16> for &Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitxor(self, rhs: &mut u16) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut u16> for &mut Ou16 {
        type Output = u16;
        #[inline(always)]
        fn bitxor(self, rhs: &mut u16) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl std::cmp::PartialEq for Ou16 {
        fn eq(&self, rhs: &Self) -> bool {
            self.value() == rhs.value()
        }
        fn ne(&self, rhs: &Self) -> bool {
            self.value() != rhs.value()
        }
    }
    impl std::cmp::Eq for Ou16 {}
    impl std::cmp::PartialEq<u16> for Ou16 {
        fn eq(&self, rhs: &u16) -> bool {
            self.value() == *rhs
        }
    }
    impl std::cmp::PartialEq<Ou16> for u16 {
        fn eq(&self, rhs: &Ou16) -> bool {
            *self == rhs.value()
        }
    }
    impl std::cmp::PartialOrd for Ou16 {
        fn partial_cmp(&self, rhs: &Self) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Self) -> bool {
            self.value() < rhs.value()
        }
        fn le(&self, rhs: &Self) -> bool {
            self.value() <= rhs.value()
        }
        fn gt(&self, rhs: &Self) -> bool {
            self.value() > rhs.value()
        }
        fn ge(&self, rhs: &Self) -> bool {
            self.value() >= rhs.value()
        }
    }
    impl std::cmp::PartialOrd<u16> for Ou16 {
        fn partial_cmp(&self, rhs: &u16) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(rhs)
        }
        fn lt(&self, rhs: &u16) -> bool {
            self.value() < *rhs
        }
        fn le(&self, rhs: &u16) -> bool {
            self.value() <= *rhs
        }
        fn gt(&self, rhs: &u16) -> bool {
            self.value() > *rhs
        }
        fn ge(&self, rhs: &u16) -> bool {
            self.value() >= *rhs
        }
    }
    impl std::cmp::PartialOrd<Ou16> for u16 {
        fn partial_cmp(&self, rhs: &Ou16) -> Option<std::cmp::Ordering> {
            self.partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Ou16) -> bool {
            *self < rhs.value()
        }
        fn le(&self, rhs: &Ou16) -> bool {
            *self <= rhs.value()
        }
        fn gt(&self, rhs: &Ou16) -> bool {
            *self > rhs.value()
        }
        fn ge(&self, rhs: &Ou16) -> bool {
            *self >= rhs.value()
        }
    }
    impl std::cmp::Ord for Ou16 {
        fn cmp(&self, rhs: &Self) -> std::cmp::Ordering {
            self.value().cmp(&rhs.value())
        }
    }
}
pub use oeu16::{Ou16, Eu16};
pub mod oeu32 {
    use std::ops::*;
    use crate::custom_ops::{CustomInitialize, CustomAssign};
    static MAGIC: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(
        (7895123i128 | (7895123i128 << 60)) as usize,
    );
    ///Eu32 is the basic storage unit of Ou32
    /// it would prevent Cheat Engine from figure out what is changed, thus stop Cheat Engine
    /// modify the value.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub enum Eu32 {
        SS(u32, u32),
        SC(u32, Ou32),
        CS(Ou32, u32),
        CC(Ou32, Ou32),
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Eu32 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            match self {
                Self::SS(__self_0, __self_1) => {
                    Eu32::SS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    Eu32::SC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    Eu32::CS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    Eu32::CC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Eu32 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            match self {
                Self::SS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SC",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CC",
                        __self_0,
                        &__self_1,
                    )
                }
            }
        }
    }
    ///Ou32 is the obfuscate version of u32
    /// it acts quite like the original primitive type, but will prevent most Cheat Engine user
    /// from modifying it unless they are very familar with both Rust program and your code.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub struct Ou32 {
        pub status: u32,
        pub val: Box<Eu32>,
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Ou32 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            Ou32 {
                status: ::core::clone::Clone::clone(&self.status),
                val: ::core::clone::Clone::clone(&self.val),
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Ou32 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(
                f,
                "Ou32 status val",
                &self.status,
                &&self.val,
            )
        }
    }
    impl Eu32 {
        fn _magic() -> u32 {
            let a = ();
            &a as *const () as u32
        }
        fn magic() -> u32 {
            use std::sync::atomic::Ordering::Relaxed;
            let c = MAGIC.load(Relaxed);
            let next = c.wrapping_mul(c.wrapping_add(1)).wrapping_mul(6).wrapping_add(1);
            let next = if next == c { Self::_magic() as usize } else { next };
            MAGIC.store(next, Relaxed);
            c as u32
        }
        #[inline(always)]
        fn new_basic(val: u32) -> Self {
            let m = Self::magic().wrapping_mul(val);
            Self::SS(m, val ^ m)
        }
        #[inline(always)]
        fn new_sc(val: u32, c2: Ou32) -> Self {
            Self::SC(val ^ c2.value(), c2)
        }
        #[inline(always)]
        fn new_cs(mut val: u32, c1: Ou32) -> Self {
            val ^= c1.value();
            Self::CS(c1, val)
        }
        #[inline(always)]
        fn new_cc(c1: Ou32, c2: Ou32) -> Self {
            Self::CC(c1, c2)
        }
        #[inline(always)]
        fn value(&self) -> u32 {
            match self {
                Self::SS(a, b) => a ^ b,
                Self::SC(a, b) => a ^ b.value(),
                Self::CS(a, b) => a.value() ^ b,
                Self::CC(a, b) => a.value() ^ b.value(),
            }
        }
    }
    impl Ou32 {
        pub const MAGIC: u32 = (7895123i128 | (7895123i128 << 60)) as u32;
        #[inline(always)]
        pub fn new_basic(val: u32) -> Self {
            let m = Eu32::magic() ^ val;
            Self {
                status: m ^ val,
                val: Box::new(Eu32::new_basic(val)),
            }
        }
        #[inline(always)]
        pub fn new_cs(val: u32, c1: Self) -> Self {
            let m = Eu32::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Eu32::new_cs(val, c1)),
            }
        }
        #[inline(always)]
        pub fn new_sc(val: u32, c2: Self) -> Self {
            let m = Eu32::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Eu32::new_sc(val, c2)),
            }
        }
        #[inline(always)]
        pub fn new(val: u32) -> Self {
            let m = Eu32::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Eu32::new_cc(Self::new_basic(val ^ m), Self::new_basic(m))),
            }
        }
        #[inline(always)]
        pub fn new_cssc(val: u32) -> Self {
            let m = Eu32::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(
                    Eu32::new_cc(
                        Self::new_cs(val ^ m, Self::new_basic(m ^ val ^ Self::MAGIC)),
                        Self::new_sc(m, Self::new_basic(val ^ Self::MAGIC)),
                    ),
                ),
            }
        }
        #[inline(always)]
        pub fn from_raw(tuple: (u32, Eu32)) -> Self {
            Self {
                status: tuple.0,
                val: Box::new(tuple.1),
            }
        }
        #[inline(always)]
        pub fn into_raw(self) -> (u32, Eu32) {
            (self.status, *self.val)
        }
        #[inline(always)]
        pub fn value(&self) -> u32 {
            self.val.value()
        }
        pub fn assign(&mut self, mut val: u32) {
            if self.status & 31 == 0 {
                let tmp = 3511 as u32 + self.value().wrapping_mul(Self::MAGIC);
                self.status += tmp & (-32i128) as u32;
                val ^= self.value() ^ tmp;
                match *self.val {
                    Eu32::SS(ref mut a, ref mut b) => {
                        *a ^= val;
                        *b ^= tmp;
                    }
                    Eu32::SC(ref mut a, ref mut b) | Eu32::CS(ref mut b, ref mut a) => {
                        *a ^= val;
                        b.assign(tmp ^ b.value())
                    }
                    Eu32::CC(ref mut a, ref mut b) => {
                        a.assign(val ^ a.value());
                        b.assign(tmp ^ b.value())
                    }
                }
            } else {
                val ^= self.value();
                if self.status & 32 == 0 {
                    match *self.val {
                        Eu32::SS(ref mut a, _) | Eu32::SC(ref mut a, _) => *a ^= val,
                        Eu32::CS(ref mut a, _) | Eu32::CC(ref mut a, _) => {
                            a.assign(val ^ a.value())
                        }
                    }
                } else {
                    match *self.val {
                        Eu32::SS(_, ref mut a) | Eu32::CS(_, ref mut a) => *a ^= val,
                        Eu32::SC(_, ref mut a) | Eu32::CC(_, ref mut a) => {
                            a.assign(val ^ a.value())
                        }
                    }
                }
            }
            self.status += Self::MAGIC;
        }
    }
    impl std::fmt::Display for Ou32 {
        #[inline(always)]
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
            self.value().fmt(f)
        }
    }
    impl CustomAssign<u32> for Ou32 {
        #[inline(always)]
        fn custom_assign(&mut self, rhs: u32) {
            self.assign(rhs);
        }
    }
    impl CustomInitialize<u32> for Ou32 {
        #[inline(always)]
        fn custom_initialize(rhs: u32) -> Self {
            Self::new(rhs)
        }
    }
    default impl<T: Into<u32>> CustomAssign<T> for Ou32 {
        #[inline(always)]
        default fn custom_assign(&mut self, rhs: T) {
            self.assign(rhs.into());
        }
    }
    default impl<T: Into<u32>> CustomInitialize<T> for Ou32 {
        #[inline(always)]
        default fn custom_initialize(rhs: T) -> Self {
            Self::new(rhs.into())
        }
    }
    impl<T> AddAssign<T> for Ou32
    where
        u32: Add<T, Output = u32>,
    {
        #[inline(always)]
        fn add_assign(&mut self, rhs: T) {
            self.assign(self.value().add(rhs))
        }
    }
    impl AddAssign for Ou32 {
        #[inline(always)]
        fn add_assign(&mut self, rhs: Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl AddAssign<&Ou32> for Ou32 {
        #[inline(always)]
        fn add_assign(&mut self, rhs: &Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl Add<Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn add(self, rhs: Ou32) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn add(self, rhs: Ou32) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn add(self, rhs: Ou32) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn add(self, rhs: &Ou32) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn add(self, rhs: &Ou32) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn add(self, rhs: &Ou32) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn add(self, rhs: &mut Ou32) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn add(self, rhs: &mut Ou32) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn add(self, rhs: &mut Ou32) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn add(self, rhs: u32) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn add(self, rhs: u32) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn add(self, rhs: u32) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<&u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn add(self, rhs: &u32) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn add(self, rhs: &u32) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn add(self, rhs: &u32) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn add(self, rhs: &mut u32) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn add(self, rhs: &mut u32) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn add(self, rhs: &mut u32) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl<T> SubAssign<T> for Ou32
    where
        u32: Sub<T, Output = u32>,
    {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: T) {
            self.assign(self.value().sub(rhs))
        }
    }
    impl SubAssign for Ou32 {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl SubAssign<&Ou32> for Ou32 {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: &Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl Sub<Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn sub(self, rhs: Ou32) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn sub(self, rhs: Ou32) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn sub(self, rhs: Ou32) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn sub(self, rhs: &Ou32) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn sub(self, rhs: &Ou32) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn sub(self, rhs: &Ou32) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn sub(self, rhs: &mut Ou32) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn sub(self, rhs: &mut Ou32) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn sub(self, rhs: &mut Ou32) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn sub(self, rhs: u32) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn sub(self, rhs: u32) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn sub(self, rhs: u32) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<&u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn sub(self, rhs: &u32) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn sub(self, rhs: &u32) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn sub(self, rhs: &u32) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn sub(self, rhs: &mut u32) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn sub(self, rhs: &mut u32) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn sub(self, rhs: &mut u32) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl<T> MulAssign<T> for Ou32
    where
        u32: Mul<T, Output = u32>,
    {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: T) {
            self.assign(self.value().mul(rhs))
        }
    }
    impl MulAssign for Ou32 {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl MulAssign<&Ou32> for Ou32 {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: &Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl Mul<Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn mul(self, rhs: Ou32) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn mul(self, rhs: Ou32) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn mul(self, rhs: Ou32) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn mul(self, rhs: &Ou32) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn mul(self, rhs: &Ou32) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn mul(self, rhs: &Ou32) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn mul(self, rhs: &mut Ou32) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn mul(self, rhs: &mut Ou32) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn mul(self, rhs: &mut Ou32) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn mul(self, rhs: u32) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn mul(self, rhs: u32) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn mul(self, rhs: u32) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<&u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn mul(self, rhs: &u32) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn mul(self, rhs: &u32) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn mul(self, rhs: &u32) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn mul(self, rhs: &mut u32) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn mul(self, rhs: &mut u32) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn mul(self, rhs: &mut u32) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl<T> DivAssign<T> for Ou32
    where
        u32: Div<T, Output = u32>,
    {
        #[inline(always)]
        fn div_assign(&mut self, rhs: T) {
            self.assign(self.value().div(rhs))
        }
    }
    impl DivAssign for Ou32 {
        #[inline(always)]
        fn div_assign(&mut self, rhs: Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl DivAssign<&Ou32> for Ou32 {
        #[inline(always)]
        fn div_assign(&mut self, rhs: &Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl Div<Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn div(self, rhs: Ou32) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn div(self, rhs: Ou32) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn div(self, rhs: Ou32) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn div(self, rhs: &Ou32) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn div(self, rhs: &Ou32) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn div(self, rhs: &Ou32) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn div(self, rhs: &mut Ou32) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn div(self, rhs: &mut Ou32) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn div(self, rhs: &mut Ou32) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn div(self, rhs: u32) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn div(self, rhs: u32) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn div(self, rhs: u32) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<&u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn div(self, rhs: &u32) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn div(self, rhs: &u32) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn div(self, rhs: &u32) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn div(self, rhs: &mut u32) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn div(self, rhs: &mut u32) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn div(self, rhs: &mut u32) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl<T> RemAssign<T> for Ou32
    where
        u32: Rem<T, Output = u32>,
    {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: T) {
            self.assign(self.value().rem(rhs))
        }
    }
    impl RemAssign for Ou32 {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl RemAssign<&Ou32> for Ou32 {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: &Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl Rem<Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn rem(self, rhs: Ou32) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn rem(self, rhs: Ou32) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn rem(self, rhs: Ou32) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn rem(self, rhs: &Ou32) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn rem(self, rhs: &Ou32) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn rem(self, rhs: &Ou32) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn rem(self, rhs: &mut Ou32) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn rem(self, rhs: &mut Ou32) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn rem(self, rhs: &mut Ou32) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn rem(self, rhs: u32) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn rem(self, rhs: u32) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn rem(self, rhs: u32) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<&u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn rem(self, rhs: &u32) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn rem(self, rhs: &u32) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn rem(self, rhs: &u32) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn rem(self, rhs: &mut u32) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn rem(self, rhs: &mut u32) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn rem(self, rhs: &mut u32) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl<T> ShlAssign<T> for Ou32
    where
        u32: Shl<T, Output = u32>,
    {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: T) {
            self.assign(self.value().shl(rhs))
        }
    }
    impl ShlAssign for Ou32 {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl ShlAssign<&Ou32> for Ou32 {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl Shl<Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shl(self, rhs: Ou32) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shl(self, rhs: Ou32) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shl(self, rhs: Ou32) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shl(self, rhs: &Ou32) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shl(self, rhs: &Ou32) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shl(self, rhs: &Ou32) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shl(self, rhs: &mut Ou32) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shl(self, rhs: &mut Ou32) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shl(self, rhs: &mut Ou32) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shl(self, rhs: u32) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shl(self, rhs: u32) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shl(self, rhs: u32) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<&u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shl(self, rhs: &u32) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shl(self, rhs: &u32) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shl(self, rhs: &u32) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shl(self, rhs: &mut u32) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shl(self, rhs: &mut u32) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shl(self, rhs: &mut u32) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl<T> ShrAssign<T> for Ou32
    where
        u32: Shr<T, Output = u32>,
    {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: T) {
            self.assign(self.value().shr(rhs))
        }
    }
    impl ShrAssign for Ou32 {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl ShrAssign<&Ou32> for Ou32 {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl Shr<Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shr(self, rhs: Ou32) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shr(self, rhs: Ou32) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shr(self, rhs: Ou32) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shr(self, rhs: &Ou32) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shr(self, rhs: &Ou32) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shr(self, rhs: &Ou32) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shr(self, rhs: &mut Ou32) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shr(self, rhs: &mut Ou32) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shr(self, rhs: &mut Ou32) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shr(self, rhs: u32) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shr(self, rhs: u32) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shr(self, rhs: u32) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<&u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shr(self, rhs: &u32) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shr(self, rhs: &u32) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shr(self, rhs: &u32) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shr(self, rhs: &mut u32) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shr(self, rhs: &mut u32) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn shr(self, rhs: &mut u32) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl<T> BitAndAssign<T> for Ou32
    where
        u32: BitAnd<T, Output = u32>,
    {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: T) {
            self.assign(self.value().bitand(rhs))
        }
    }
    impl BitAndAssign for Ou32 {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAndAssign<&Ou32> for Ou32 {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAnd<Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitand(self, rhs: Ou32) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitand(self, rhs: Ou32) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitand(self, rhs: Ou32) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitand(self, rhs: &Ou32) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitand(self, rhs: &Ou32) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitand(self, rhs: &Ou32) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitand(self, rhs: &mut Ou32) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitand(self, rhs: &mut Ou32) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitand(self, rhs: &mut Ou32) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitand(self, rhs: u32) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitand(self, rhs: u32) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitand(self, rhs: u32) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<&u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitand(self, rhs: &u32) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitand(self, rhs: &u32) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitand(self, rhs: &u32) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitand(self, rhs: &mut u32) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitand(self, rhs: &mut u32) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitand(self, rhs: &mut u32) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl<T> BitOrAssign<T> for Ou32
    where
        u32: BitOr<T, Output = u32>,
    {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitor(rhs))
        }
    }
    impl BitOrAssign for Ou32 {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOrAssign<&Ou32> for Ou32 {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOr<Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitor(self, rhs: Ou32) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitor(self, rhs: Ou32) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitor(self, rhs: Ou32) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitor(self, rhs: &Ou32) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitor(self, rhs: &Ou32) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitor(self, rhs: &Ou32) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitor(self, rhs: &mut Ou32) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitor(self, rhs: &mut Ou32) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitor(self, rhs: &mut Ou32) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitor(self, rhs: u32) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitor(self, rhs: u32) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitor(self, rhs: u32) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<&u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitor(self, rhs: &u32) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitor(self, rhs: &u32) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitor(self, rhs: &u32) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitor(self, rhs: &mut u32) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitor(self, rhs: &mut u32) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitor(self, rhs: &mut u32) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl<T> BitXorAssign<T> for Ou32
    where
        u32: BitXor<T, Output = u32>,
    {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitxor(rhs))
        }
    }
    impl BitXorAssign for Ou32 {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXorAssign<&Ou32> for Ou32 {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXor<Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitxor(self, rhs: Ou32) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitxor(self, rhs: Ou32) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitxor(self, rhs: Ou32) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitxor(self, rhs: &Ou32) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitxor(self, rhs: &Ou32) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitxor(self, rhs: &Ou32) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Ou32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Ou32) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Ou32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Ou32) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Ou32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Ou32) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitxor(self, rhs: u32) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitxor(self, rhs: u32) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitxor(self, rhs: u32) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<&u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitxor(self, rhs: &u32) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitxor(self, rhs: &u32) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitxor(self, rhs: &u32) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut u32> for Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitxor(self, rhs: &mut u32) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut u32> for &Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitxor(self, rhs: &mut u32) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut u32> for &mut Ou32 {
        type Output = u32;
        #[inline(always)]
        fn bitxor(self, rhs: &mut u32) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl std::cmp::PartialEq for Ou32 {
        fn eq(&self, rhs: &Self) -> bool {
            self.value() == rhs.value()
        }
        fn ne(&self, rhs: &Self) -> bool {
            self.value() != rhs.value()
        }
    }
    impl std::cmp::Eq for Ou32 {}
    impl std::cmp::PartialEq<u32> for Ou32 {
        fn eq(&self, rhs: &u32) -> bool {
            self.value() == *rhs
        }
    }
    impl std::cmp::PartialEq<Ou32> for u32 {
        fn eq(&self, rhs: &Ou32) -> bool {
            *self == rhs.value()
        }
    }
    impl std::cmp::PartialOrd for Ou32 {
        fn partial_cmp(&self, rhs: &Self) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Self) -> bool {
            self.value() < rhs.value()
        }
        fn le(&self, rhs: &Self) -> bool {
            self.value() <= rhs.value()
        }
        fn gt(&self, rhs: &Self) -> bool {
            self.value() > rhs.value()
        }
        fn ge(&self, rhs: &Self) -> bool {
            self.value() >= rhs.value()
        }
    }
    impl std::cmp::PartialOrd<u32> for Ou32 {
        fn partial_cmp(&self, rhs: &u32) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(rhs)
        }
        fn lt(&self, rhs: &u32) -> bool {
            self.value() < *rhs
        }
        fn le(&self, rhs: &u32) -> bool {
            self.value() <= *rhs
        }
        fn gt(&self, rhs: &u32) -> bool {
            self.value() > *rhs
        }
        fn ge(&self, rhs: &u32) -> bool {
            self.value() >= *rhs
        }
    }
    impl std::cmp::PartialOrd<Ou32> for u32 {
        fn partial_cmp(&self, rhs: &Ou32) -> Option<std::cmp::Ordering> {
            self.partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Ou32) -> bool {
            *self < rhs.value()
        }
        fn le(&self, rhs: &Ou32) -> bool {
            *self <= rhs.value()
        }
        fn gt(&self, rhs: &Ou32) -> bool {
            *self > rhs.value()
        }
        fn ge(&self, rhs: &Ou32) -> bool {
            *self >= rhs.value()
        }
    }
    impl std::cmp::Ord for Ou32 {
        fn cmp(&self, rhs: &Self) -> std::cmp::Ordering {
            self.value().cmp(&rhs.value())
        }
    }
}
pub use oeu32::{Ou32, Eu32};
pub mod oeu64 {
    use std::ops::*;
    use crate::custom_ops::{CustomInitialize, CustomAssign};
    static MAGIC: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(
        (7895123i128 | (7895123i128 << 60)) as usize,
    );
    ///Eu64 is the basic storage unit of Ou64
    /// it would prevent Cheat Engine from figure out what is changed, thus stop Cheat Engine
    /// modify the value.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub enum Eu64 {
        SS(u64, u64),
        SC(u64, Ou64),
        CS(Ou64, u64),
        CC(Ou64, Ou64),
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Eu64 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            match self {
                Self::SS(__self_0, __self_1) => {
                    Eu64::SS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    Eu64::SC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    Eu64::CS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    Eu64::CC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Eu64 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            match self {
                Self::SS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SC",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CC",
                        __self_0,
                        &__self_1,
                    )
                }
            }
        }
    }
    ///Ou64 is the obfuscate version of u64
    /// it acts quite like the original primitive type, but will prevent most Cheat Engine user
    /// from modifying it unless they are very familar with both Rust program and your code.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub struct Ou64 {
        pub status: u64,
        pub val: Box<Eu64>,
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Ou64 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            Ou64 {
                status: ::core::clone::Clone::clone(&self.status),
                val: ::core::clone::Clone::clone(&self.val),
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Ou64 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(
                f,
                "Ou64 status val",
                &self.status,
                &&self.val,
            )
        }
    }
    impl Eu64 {
        fn _magic() -> u64 {
            let a = ();
            &a as *const () as u64
        }
        fn magic() -> u64 {
            use std::sync::atomic::Ordering::Relaxed;
            let c = MAGIC.load(Relaxed);
            let next = c.wrapping_mul(c.wrapping_add(1)).wrapping_mul(6).wrapping_add(1);
            let next = if next == c { Self::_magic() as usize } else { next };
            MAGIC.store(next, Relaxed);
            c as u64
        }
        #[inline(always)]
        fn new_basic(val: u64) -> Self {
            let m = Self::magic().wrapping_mul(val);
            Self::SS(m, val ^ m)
        }
        #[inline(always)]
        fn new_sc(val: u64, c2: Ou64) -> Self {
            Self::SC(val ^ c2.value(), c2)
        }
        #[inline(always)]
        fn new_cs(mut val: u64, c1: Ou64) -> Self {
            val ^= c1.value();
            Self::CS(c1, val)
        }
        #[inline(always)]
        fn new_cc(c1: Ou64, c2: Ou64) -> Self {
            Self::CC(c1, c2)
        }
        #[inline(always)]
        fn value(&self) -> u64 {
            match self {
                Self::SS(a, b) => a ^ b,
                Self::SC(a, b) => a ^ b.value(),
                Self::CS(a, b) => a.value() ^ b,
                Self::CC(a, b) => a.value() ^ b.value(),
            }
        }
    }
    impl Ou64 {
        pub const MAGIC: u64 = (7895123i128 | (7895123i128 << 60)) as u64;
        #[inline(always)]
        pub fn new_basic(val: u64) -> Self {
            let m = Eu64::magic() ^ val;
            Self {
                status: m ^ val,
                val: Box::new(Eu64::new_basic(val)),
            }
        }
        #[inline(always)]
        pub fn new_cs(val: u64, c1: Self) -> Self {
            let m = Eu64::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Eu64::new_cs(val, c1)),
            }
        }
        #[inline(always)]
        pub fn new_sc(val: u64, c2: Self) -> Self {
            let m = Eu64::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Eu64::new_sc(val, c2)),
            }
        }
        #[inline(always)]
        pub fn new(val: u64) -> Self {
            let m = Eu64::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Eu64::new_cc(Self::new_basic(val ^ m), Self::new_basic(m))),
            }
        }
        #[inline(always)]
        pub fn new_cssc(val: u64) -> Self {
            let m = Eu64::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(
                    Eu64::new_cc(
                        Self::new_cs(val ^ m, Self::new_basic(m ^ val ^ Self::MAGIC)),
                        Self::new_sc(m, Self::new_basic(val ^ Self::MAGIC)),
                    ),
                ),
            }
        }
        #[inline(always)]
        pub fn from_raw(tuple: (u64, Eu64)) -> Self {
            Self {
                status: tuple.0,
                val: Box::new(tuple.1),
            }
        }
        #[inline(always)]
        pub fn into_raw(self) -> (u64, Eu64) {
            (self.status, *self.val)
        }
        #[inline(always)]
        pub fn value(&self) -> u64 {
            self.val.value()
        }
        pub fn assign(&mut self, mut val: u64) {
            if self.status & 31 == 0 {
                let tmp = 3511 as u64 + self.value().wrapping_mul(Self::MAGIC);
                self.status += tmp & (-32i128) as u64;
                val ^= self.value() ^ tmp;
                match *self.val {
                    Eu64::SS(ref mut a, ref mut b) => {
                        *a ^= val;
                        *b ^= tmp;
                    }
                    Eu64::SC(ref mut a, ref mut b) | Eu64::CS(ref mut b, ref mut a) => {
                        *a ^= val;
                        b.assign(tmp ^ b.value())
                    }
                    Eu64::CC(ref mut a, ref mut b) => {
                        a.assign(val ^ a.value());
                        b.assign(tmp ^ b.value())
                    }
                }
            } else {
                val ^= self.value();
                if self.status & 32 == 0 {
                    match *self.val {
                        Eu64::SS(ref mut a, _) | Eu64::SC(ref mut a, _) => *a ^= val,
                        Eu64::CS(ref mut a, _) | Eu64::CC(ref mut a, _) => {
                            a.assign(val ^ a.value())
                        }
                    }
                } else {
                    match *self.val {
                        Eu64::SS(_, ref mut a) | Eu64::CS(_, ref mut a) => *a ^= val,
                        Eu64::SC(_, ref mut a) | Eu64::CC(_, ref mut a) => {
                            a.assign(val ^ a.value())
                        }
                    }
                }
            }
            self.status += Self::MAGIC;
        }
    }
    impl std::fmt::Display for Ou64 {
        #[inline(always)]
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
            self.value().fmt(f)
        }
    }
    impl CustomAssign<u64> for Ou64 {
        #[inline(always)]
        fn custom_assign(&mut self, rhs: u64) {
            self.assign(rhs);
        }
    }
    impl CustomInitialize<u64> for Ou64 {
        #[inline(always)]
        fn custom_initialize(rhs: u64) -> Self {
            Self::new(rhs)
        }
    }
    default impl<T: Into<u64>> CustomAssign<T> for Ou64 {
        #[inline(always)]
        default fn custom_assign(&mut self, rhs: T) {
            self.assign(rhs.into());
        }
    }
    default impl<T: Into<u64>> CustomInitialize<T> for Ou64 {
        #[inline(always)]
        default fn custom_initialize(rhs: T) -> Self {
            Self::new(rhs.into())
        }
    }
    impl<T> AddAssign<T> for Ou64
    where
        u64: Add<T, Output = u64>,
    {
        #[inline(always)]
        fn add_assign(&mut self, rhs: T) {
            self.assign(self.value().add(rhs))
        }
    }
    impl AddAssign for Ou64 {
        #[inline(always)]
        fn add_assign(&mut self, rhs: Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl AddAssign<&Ou64> for Ou64 {
        #[inline(always)]
        fn add_assign(&mut self, rhs: &Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl Add<Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn add(self, rhs: Ou64) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn add(self, rhs: Ou64) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn add(self, rhs: Ou64) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn add(self, rhs: &Ou64) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn add(self, rhs: &Ou64) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn add(self, rhs: &Ou64) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn add(self, rhs: &mut Ou64) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn add(self, rhs: &mut Ou64) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn add(self, rhs: &mut Ou64) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn add(self, rhs: u64) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn add(self, rhs: u64) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn add(self, rhs: u64) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<&u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn add(self, rhs: &u64) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn add(self, rhs: &u64) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn add(self, rhs: &u64) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn add(self, rhs: &mut u64) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn add(self, rhs: &mut u64) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn add(self, rhs: &mut u64) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl<T> SubAssign<T> for Ou64
    where
        u64: Sub<T, Output = u64>,
    {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: T) {
            self.assign(self.value().sub(rhs))
        }
    }
    impl SubAssign for Ou64 {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl SubAssign<&Ou64> for Ou64 {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: &Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl Sub<Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn sub(self, rhs: Ou64) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn sub(self, rhs: Ou64) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn sub(self, rhs: Ou64) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn sub(self, rhs: &Ou64) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn sub(self, rhs: &Ou64) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn sub(self, rhs: &Ou64) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn sub(self, rhs: &mut Ou64) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn sub(self, rhs: &mut Ou64) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn sub(self, rhs: &mut Ou64) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn sub(self, rhs: u64) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn sub(self, rhs: u64) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn sub(self, rhs: u64) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<&u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn sub(self, rhs: &u64) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn sub(self, rhs: &u64) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn sub(self, rhs: &u64) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn sub(self, rhs: &mut u64) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn sub(self, rhs: &mut u64) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn sub(self, rhs: &mut u64) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl<T> MulAssign<T> for Ou64
    where
        u64: Mul<T, Output = u64>,
    {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: T) {
            self.assign(self.value().mul(rhs))
        }
    }
    impl MulAssign for Ou64 {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl MulAssign<&Ou64> for Ou64 {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: &Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl Mul<Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn mul(self, rhs: Ou64) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn mul(self, rhs: Ou64) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn mul(self, rhs: Ou64) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn mul(self, rhs: &Ou64) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn mul(self, rhs: &Ou64) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn mul(self, rhs: &Ou64) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn mul(self, rhs: &mut Ou64) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn mul(self, rhs: &mut Ou64) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn mul(self, rhs: &mut Ou64) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn mul(self, rhs: u64) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn mul(self, rhs: u64) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn mul(self, rhs: u64) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<&u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn mul(self, rhs: &u64) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn mul(self, rhs: &u64) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn mul(self, rhs: &u64) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn mul(self, rhs: &mut u64) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn mul(self, rhs: &mut u64) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn mul(self, rhs: &mut u64) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl<T> DivAssign<T> for Ou64
    where
        u64: Div<T, Output = u64>,
    {
        #[inline(always)]
        fn div_assign(&mut self, rhs: T) {
            self.assign(self.value().div(rhs))
        }
    }
    impl DivAssign for Ou64 {
        #[inline(always)]
        fn div_assign(&mut self, rhs: Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl DivAssign<&Ou64> for Ou64 {
        #[inline(always)]
        fn div_assign(&mut self, rhs: &Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl Div<Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn div(self, rhs: Ou64) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn div(self, rhs: Ou64) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn div(self, rhs: Ou64) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn div(self, rhs: &Ou64) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn div(self, rhs: &Ou64) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn div(self, rhs: &Ou64) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn div(self, rhs: &mut Ou64) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn div(self, rhs: &mut Ou64) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn div(self, rhs: &mut Ou64) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn div(self, rhs: u64) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn div(self, rhs: u64) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn div(self, rhs: u64) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<&u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn div(self, rhs: &u64) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn div(self, rhs: &u64) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn div(self, rhs: &u64) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn div(self, rhs: &mut u64) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn div(self, rhs: &mut u64) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn div(self, rhs: &mut u64) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl<T> RemAssign<T> for Ou64
    where
        u64: Rem<T, Output = u64>,
    {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: T) {
            self.assign(self.value().rem(rhs))
        }
    }
    impl RemAssign for Ou64 {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl RemAssign<&Ou64> for Ou64 {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: &Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl Rem<Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn rem(self, rhs: Ou64) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn rem(self, rhs: Ou64) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn rem(self, rhs: Ou64) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn rem(self, rhs: &Ou64) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn rem(self, rhs: &Ou64) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn rem(self, rhs: &Ou64) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn rem(self, rhs: &mut Ou64) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn rem(self, rhs: &mut Ou64) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn rem(self, rhs: &mut Ou64) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn rem(self, rhs: u64) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn rem(self, rhs: u64) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn rem(self, rhs: u64) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<&u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn rem(self, rhs: &u64) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn rem(self, rhs: &u64) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn rem(self, rhs: &u64) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn rem(self, rhs: &mut u64) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn rem(self, rhs: &mut u64) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn rem(self, rhs: &mut u64) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl<T> ShlAssign<T> for Ou64
    where
        u64: Shl<T, Output = u64>,
    {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: T) {
            self.assign(self.value().shl(rhs))
        }
    }
    impl ShlAssign for Ou64 {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl ShlAssign<&Ou64> for Ou64 {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl Shl<Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shl(self, rhs: Ou64) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shl(self, rhs: Ou64) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shl(self, rhs: Ou64) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shl(self, rhs: &Ou64) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shl(self, rhs: &Ou64) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shl(self, rhs: &Ou64) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shl(self, rhs: &mut Ou64) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shl(self, rhs: &mut Ou64) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shl(self, rhs: &mut Ou64) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shl(self, rhs: u64) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shl(self, rhs: u64) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shl(self, rhs: u64) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<&u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shl(self, rhs: &u64) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shl(self, rhs: &u64) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shl(self, rhs: &u64) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shl(self, rhs: &mut u64) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shl(self, rhs: &mut u64) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shl(self, rhs: &mut u64) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl<T> ShrAssign<T> for Ou64
    where
        u64: Shr<T, Output = u64>,
    {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: T) {
            self.assign(self.value().shr(rhs))
        }
    }
    impl ShrAssign for Ou64 {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl ShrAssign<&Ou64> for Ou64 {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl Shr<Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shr(self, rhs: Ou64) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shr(self, rhs: Ou64) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shr(self, rhs: Ou64) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shr(self, rhs: &Ou64) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shr(self, rhs: &Ou64) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shr(self, rhs: &Ou64) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shr(self, rhs: &mut Ou64) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shr(self, rhs: &mut Ou64) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shr(self, rhs: &mut Ou64) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shr(self, rhs: u64) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shr(self, rhs: u64) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shr(self, rhs: u64) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<&u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shr(self, rhs: &u64) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shr(self, rhs: &u64) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shr(self, rhs: &u64) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shr(self, rhs: &mut u64) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shr(self, rhs: &mut u64) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn shr(self, rhs: &mut u64) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl<T> BitAndAssign<T> for Ou64
    where
        u64: BitAnd<T, Output = u64>,
    {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: T) {
            self.assign(self.value().bitand(rhs))
        }
    }
    impl BitAndAssign for Ou64 {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAndAssign<&Ou64> for Ou64 {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAnd<Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitand(self, rhs: Ou64) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitand(self, rhs: Ou64) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitand(self, rhs: Ou64) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitand(self, rhs: &Ou64) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitand(self, rhs: &Ou64) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitand(self, rhs: &Ou64) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitand(self, rhs: &mut Ou64) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitand(self, rhs: &mut Ou64) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitand(self, rhs: &mut Ou64) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitand(self, rhs: u64) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitand(self, rhs: u64) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitand(self, rhs: u64) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<&u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitand(self, rhs: &u64) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitand(self, rhs: &u64) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitand(self, rhs: &u64) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitand(self, rhs: &mut u64) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitand(self, rhs: &mut u64) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitand(self, rhs: &mut u64) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl<T> BitOrAssign<T> for Ou64
    where
        u64: BitOr<T, Output = u64>,
    {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitor(rhs))
        }
    }
    impl BitOrAssign for Ou64 {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOrAssign<&Ou64> for Ou64 {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOr<Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitor(self, rhs: Ou64) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitor(self, rhs: Ou64) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitor(self, rhs: Ou64) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitor(self, rhs: &Ou64) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitor(self, rhs: &Ou64) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitor(self, rhs: &Ou64) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitor(self, rhs: &mut Ou64) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitor(self, rhs: &mut Ou64) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitor(self, rhs: &mut Ou64) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitor(self, rhs: u64) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitor(self, rhs: u64) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitor(self, rhs: u64) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<&u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitor(self, rhs: &u64) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitor(self, rhs: &u64) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitor(self, rhs: &u64) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitor(self, rhs: &mut u64) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitor(self, rhs: &mut u64) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitor(self, rhs: &mut u64) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl<T> BitXorAssign<T> for Ou64
    where
        u64: BitXor<T, Output = u64>,
    {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitxor(rhs))
        }
    }
    impl BitXorAssign for Ou64 {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXorAssign<&Ou64> for Ou64 {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXor<Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitxor(self, rhs: Ou64) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitxor(self, rhs: Ou64) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitxor(self, rhs: Ou64) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitxor(self, rhs: &Ou64) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitxor(self, rhs: &Ou64) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitxor(self, rhs: &Ou64) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Ou64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Ou64) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Ou64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Ou64) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Ou64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Ou64) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitxor(self, rhs: u64) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitxor(self, rhs: u64) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitxor(self, rhs: u64) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<&u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitxor(self, rhs: &u64) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitxor(self, rhs: &u64) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitxor(self, rhs: &u64) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut u64> for Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitxor(self, rhs: &mut u64) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut u64> for &Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitxor(self, rhs: &mut u64) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut u64> for &mut Ou64 {
        type Output = u64;
        #[inline(always)]
        fn bitxor(self, rhs: &mut u64) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl std::cmp::PartialEq for Ou64 {
        fn eq(&self, rhs: &Self) -> bool {
            self.value() == rhs.value()
        }
        fn ne(&self, rhs: &Self) -> bool {
            self.value() != rhs.value()
        }
    }
    impl std::cmp::Eq for Ou64 {}
    impl std::cmp::PartialEq<u64> for Ou64 {
        fn eq(&self, rhs: &u64) -> bool {
            self.value() == *rhs
        }
    }
    impl std::cmp::PartialEq<Ou64> for u64 {
        fn eq(&self, rhs: &Ou64) -> bool {
            *self == rhs.value()
        }
    }
    impl std::cmp::PartialOrd for Ou64 {
        fn partial_cmp(&self, rhs: &Self) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Self) -> bool {
            self.value() < rhs.value()
        }
        fn le(&self, rhs: &Self) -> bool {
            self.value() <= rhs.value()
        }
        fn gt(&self, rhs: &Self) -> bool {
            self.value() > rhs.value()
        }
        fn ge(&self, rhs: &Self) -> bool {
            self.value() >= rhs.value()
        }
    }
    impl std::cmp::PartialOrd<u64> for Ou64 {
        fn partial_cmp(&self, rhs: &u64) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(rhs)
        }
        fn lt(&self, rhs: &u64) -> bool {
            self.value() < *rhs
        }
        fn le(&self, rhs: &u64) -> bool {
            self.value() <= *rhs
        }
        fn gt(&self, rhs: &u64) -> bool {
            self.value() > *rhs
        }
        fn ge(&self, rhs: &u64) -> bool {
            self.value() >= *rhs
        }
    }
    impl std::cmp::PartialOrd<Ou64> for u64 {
        fn partial_cmp(&self, rhs: &Ou64) -> Option<std::cmp::Ordering> {
            self.partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Ou64) -> bool {
            *self < rhs.value()
        }
        fn le(&self, rhs: &Ou64) -> bool {
            *self <= rhs.value()
        }
        fn gt(&self, rhs: &Ou64) -> bool {
            *self > rhs.value()
        }
        fn ge(&self, rhs: &Ou64) -> bool {
            *self >= rhs.value()
        }
    }
    impl std::cmp::Ord for Ou64 {
        fn cmp(&self, rhs: &Self) -> std::cmp::Ordering {
            self.value().cmp(&rhs.value())
        }
    }
}
pub use oeu64::{Ou64, Eu64};
pub mod oeu128 {
    use std::ops::*;
    use crate::custom_ops::{CustomInitialize, CustomAssign};
    static MAGIC: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(
        (7895123i128 | (7895123i128 << 60)) as usize,
    );
    ///Eu128 is the basic storage unit of Ou128
    /// it would prevent Cheat Engine from figure out what is changed, thus stop Cheat Engine
    /// modify the value.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub enum Eu128 {
        SS(u128, u128),
        SC(u128, Ou128),
        CS(Ou128, u128),
        CC(Ou128, Ou128),
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Eu128 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            match self {
                Self::SS(__self_0, __self_1) => {
                    Eu128::SS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    Eu128::SC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    Eu128::CS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    Eu128::CC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Eu128 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            match self {
                Self::SS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SC",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CC",
                        __self_0,
                        &__self_1,
                    )
                }
            }
        }
    }
    ///Ou128 is the obfuscate version of u128
    /// it acts quite like the original primitive type, but will prevent most Cheat Engine user
    /// from modifying it unless they are very familar with both Rust program and your code.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub struct Ou128 {
        pub status: u128,
        pub val: Box<Eu128>,
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Ou128 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            Ou128 {
                status: ::core::clone::Clone::clone(&self.status),
                val: ::core::clone::Clone::clone(&self.val),
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Ou128 {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(
                f,
                "Ou128 status val",
                &self.status,
                &&self.val,
            )
        }
    }
    impl Eu128 {
        fn _magic() -> u128 {
            let a = ();
            &a as *const () as u128
        }
        fn magic() -> u128 {
            use std::sync::atomic::Ordering::Relaxed;
            let c = MAGIC.load(Relaxed);
            let next = c.wrapping_mul(c.wrapping_add(1)).wrapping_mul(6).wrapping_add(1);
            let next = if next == c { Self::_magic() as usize } else { next };
            MAGIC.store(next, Relaxed);
            c as u128
        }
        #[inline(always)]
        fn new_basic(val: u128) -> Self {
            let m = Self::magic().wrapping_mul(val);
            Self::SS(m, val ^ m)
        }
        #[inline(always)]
        fn new_sc(val: u128, c2: Ou128) -> Self {
            Self::SC(val ^ c2.value(), c2)
        }
        #[inline(always)]
        fn new_cs(mut val: u128, c1: Ou128) -> Self {
            val ^= c1.value();
            Self::CS(c1, val)
        }
        #[inline(always)]
        fn new_cc(c1: Ou128, c2: Ou128) -> Self {
            Self::CC(c1, c2)
        }
        #[inline(always)]
        fn value(&self) -> u128 {
            match self {
                Self::SS(a, b) => a ^ b,
                Self::SC(a, b) => a ^ b.value(),
                Self::CS(a, b) => a.value() ^ b,
                Self::CC(a, b) => a.value() ^ b.value(),
            }
        }
    }
    impl Ou128 {
        pub const MAGIC: u128 = (7895123i128 | (7895123i128 << 60)) as u128;
        #[inline(always)]
        pub fn new_basic(val: u128) -> Self {
            let m = Eu128::magic() ^ val;
            Self {
                status: m ^ val,
                val: Box::new(Eu128::new_basic(val)),
            }
        }
        #[inline(always)]
        pub fn new_cs(val: u128, c1: Self) -> Self {
            let m = Eu128::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Eu128::new_cs(val, c1)),
            }
        }
        #[inline(always)]
        pub fn new_sc(val: u128, c2: Self) -> Self {
            let m = Eu128::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Eu128::new_sc(val, c2)),
            }
        }
        #[inline(always)]
        pub fn new(val: u128) -> Self {
            let m = Eu128::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(
                    Eu128::new_cc(Self::new_basic(val ^ m), Self::new_basic(m)),
                ),
            }
        }
        #[inline(always)]
        pub fn new_cssc(val: u128) -> Self {
            let m = Eu128::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(
                    Eu128::new_cc(
                        Self::new_cs(val ^ m, Self::new_basic(m ^ val ^ Self::MAGIC)),
                        Self::new_sc(m, Self::new_basic(val ^ Self::MAGIC)),
                    ),
                ),
            }
        }
        #[inline(always)]
        pub fn from_raw(tuple: (u128, Eu128)) -> Self {
            Self {
                status: tuple.0,
                val: Box::new(tuple.1),
            }
        }
        #[inline(always)]
        pub fn into_raw(self) -> (u128, Eu128) {
            (self.status, *self.val)
        }
        #[inline(always)]
        pub fn value(&self) -> u128 {
            self.val.value()
        }
        pub fn assign(&mut self, mut val: u128) {
            if self.status & 31 == 0 {
                let tmp = 3511 as u128 + self.value().wrapping_mul(Self::MAGIC);
                self.status += tmp & (-32i128) as u128;
                val ^= self.value() ^ tmp;
                match *self.val {
                    Eu128::SS(ref mut a, ref mut b) => {
                        *a ^= val;
                        *b ^= tmp;
                    }
                    Eu128::SC(ref mut a, ref mut b)
                    | Eu128::CS(ref mut b, ref mut a) => {
                        *a ^= val;
                        b.assign(tmp ^ b.value())
                    }
                    Eu128::CC(ref mut a, ref mut b) => {
                        a.assign(val ^ a.value());
                        b.assign(tmp ^ b.value())
                    }
                }
            } else {
                val ^= self.value();
                if self.status & 32 == 0 {
                    match *self.val {
                        Eu128::SS(ref mut a, _) | Eu128::SC(ref mut a, _) => *a ^= val,
                        Eu128::CS(ref mut a, _) | Eu128::CC(ref mut a, _) => {
                            a.assign(val ^ a.value())
                        }
                    }
                } else {
                    match *self.val {
                        Eu128::SS(_, ref mut a) | Eu128::CS(_, ref mut a) => *a ^= val,
                        Eu128::SC(_, ref mut a) | Eu128::CC(_, ref mut a) => {
                            a.assign(val ^ a.value())
                        }
                    }
                }
            }
            self.status += Self::MAGIC;
        }
    }
    impl std::fmt::Display for Ou128 {
        #[inline(always)]
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
            self.value().fmt(f)
        }
    }
    impl CustomAssign<u128> for Ou128 {
        #[inline(always)]
        fn custom_assign(&mut self, rhs: u128) {
            self.assign(rhs);
        }
    }
    impl CustomInitialize<u128> for Ou128 {
        #[inline(always)]
        fn custom_initialize(rhs: u128) -> Self {
            Self::new(rhs)
        }
    }
    default impl<T: Into<u128>> CustomAssign<T> for Ou128 {
        #[inline(always)]
        default fn custom_assign(&mut self, rhs: T) {
            self.assign(rhs.into());
        }
    }
    default impl<T: Into<u128>> CustomInitialize<T> for Ou128 {
        #[inline(always)]
        default fn custom_initialize(rhs: T) -> Self {
            Self::new(rhs.into())
        }
    }
    impl<T> AddAssign<T> for Ou128
    where
        u128: Add<T, Output = u128>,
    {
        #[inline(always)]
        fn add_assign(&mut self, rhs: T) {
            self.assign(self.value().add(rhs))
        }
    }
    impl AddAssign for Ou128 {
        #[inline(always)]
        fn add_assign(&mut self, rhs: Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl AddAssign<&Ou128> for Ou128 {
        #[inline(always)]
        fn add_assign(&mut self, rhs: &Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl Add<Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn add(self, rhs: Ou128) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn add(self, rhs: Ou128) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn add(self, rhs: Ou128) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn add(self, rhs: &Ou128) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn add(self, rhs: &Ou128) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn add(self, rhs: &Ou128) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn add(self, rhs: &mut Ou128) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn add(self, rhs: &mut Ou128) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn add(self, rhs: &mut Ou128) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn add(self, rhs: u128) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn add(self, rhs: u128) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn add(self, rhs: u128) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<&u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn add(self, rhs: &u128) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn add(self, rhs: &u128) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn add(self, rhs: &u128) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn add(self, rhs: &mut u128) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn add(self, rhs: &mut u128) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn add(self, rhs: &mut u128) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl<T> SubAssign<T> for Ou128
    where
        u128: Sub<T, Output = u128>,
    {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: T) {
            self.assign(self.value().sub(rhs))
        }
    }
    impl SubAssign for Ou128 {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl SubAssign<&Ou128> for Ou128 {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: &Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl Sub<Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn sub(self, rhs: Ou128) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn sub(self, rhs: Ou128) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn sub(self, rhs: Ou128) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn sub(self, rhs: &Ou128) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn sub(self, rhs: &Ou128) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn sub(self, rhs: &Ou128) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn sub(self, rhs: &mut Ou128) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn sub(self, rhs: &mut Ou128) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn sub(self, rhs: &mut Ou128) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn sub(self, rhs: u128) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn sub(self, rhs: u128) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn sub(self, rhs: u128) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<&u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn sub(self, rhs: &u128) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn sub(self, rhs: &u128) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn sub(self, rhs: &u128) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn sub(self, rhs: &mut u128) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn sub(self, rhs: &mut u128) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn sub(self, rhs: &mut u128) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl<T> MulAssign<T> for Ou128
    where
        u128: Mul<T, Output = u128>,
    {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: T) {
            self.assign(self.value().mul(rhs))
        }
    }
    impl MulAssign for Ou128 {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl MulAssign<&Ou128> for Ou128 {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: &Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl Mul<Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn mul(self, rhs: Ou128) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn mul(self, rhs: Ou128) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn mul(self, rhs: Ou128) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn mul(self, rhs: &Ou128) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn mul(self, rhs: &Ou128) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn mul(self, rhs: &Ou128) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn mul(self, rhs: &mut Ou128) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn mul(self, rhs: &mut Ou128) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn mul(self, rhs: &mut Ou128) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn mul(self, rhs: u128) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn mul(self, rhs: u128) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn mul(self, rhs: u128) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<&u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn mul(self, rhs: &u128) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn mul(self, rhs: &u128) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn mul(self, rhs: &u128) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn mul(self, rhs: &mut u128) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn mul(self, rhs: &mut u128) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn mul(self, rhs: &mut u128) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl<T> DivAssign<T> for Ou128
    where
        u128: Div<T, Output = u128>,
    {
        #[inline(always)]
        fn div_assign(&mut self, rhs: T) {
            self.assign(self.value().div(rhs))
        }
    }
    impl DivAssign for Ou128 {
        #[inline(always)]
        fn div_assign(&mut self, rhs: Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl DivAssign<&Ou128> for Ou128 {
        #[inline(always)]
        fn div_assign(&mut self, rhs: &Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl Div<Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn div(self, rhs: Ou128) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn div(self, rhs: Ou128) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn div(self, rhs: Ou128) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn div(self, rhs: &Ou128) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn div(self, rhs: &Ou128) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn div(self, rhs: &Ou128) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn div(self, rhs: &mut Ou128) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn div(self, rhs: &mut Ou128) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn div(self, rhs: &mut Ou128) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn div(self, rhs: u128) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn div(self, rhs: u128) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn div(self, rhs: u128) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<&u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn div(self, rhs: &u128) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn div(self, rhs: &u128) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn div(self, rhs: &u128) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn div(self, rhs: &mut u128) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn div(self, rhs: &mut u128) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn div(self, rhs: &mut u128) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl<T> RemAssign<T> for Ou128
    where
        u128: Rem<T, Output = u128>,
    {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: T) {
            self.assign(self.value().rem(rhs))
        }
    }
    impl RemAssign for Ou128 {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl RemAssign<&Ou128> for Ou128 {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: &Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl Rem<Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn rem(self, rhs: Ou128) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn rem(self, rhs: Ou128) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn rem(self, rhs: Ou128) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn rem(self, rhs: &Ou128) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn rem(self, rhs: &Ou128) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn rem(self, rhs: &Ou128) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn rem(self, rhs: &mut Ou128) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn rem(self, rhs: &mut Ou128) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn rem(self, rhs: &mut Ou128) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn rem(self, rhs: u128) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn rem(self, rhs: u128) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn rem(self, rhs: u128) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<&u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn rem(self, rhs: &u128) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn rem(self, rhs: &u128) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn rem(self, rhs: &u128) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn rem(self, rhs: &mut u128) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn rem(self, rhs: &mut u128) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn rem(self, rhs: &mut u128) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl<T> ShlAssign<T> for Ou128
    where
        u128: Shl<T, Output = u128>,
    {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: T) {
            self.assign(self.value().shl(rhs))
        }
    }
    impl ShlAssign for Ou128 {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl ShlAssign<&Ou128> for Ou128 {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl Shl<Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shl(self, rhs: Ou128) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shl(self, rhs: Ou128) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shl(self, rhs: Ou128) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shl(self, rhs: &Ou128) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shl(self, rhs: &Ou128) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shl(self, rhs: &Ou128) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shl(self, rhs: &mut Ou128) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shl(self, rhs: &mut Ou128) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shl(self, rhs: &mut Ou128) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shl(self, rhs: u128) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shl(self, rhs: u128) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shl(self, rhs: u128) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<&u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shl(self, rhs: &u128) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shl(self, rhs: &u128) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shl(self, rhs: &u128) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shl(self, rhs: &mut u128) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shl(self, rhs: &mut u128) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shl(self, rhs: &mut u128) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl<T> ShrAssign<T> for Ou128
    where
        u128: Shr<T, Output = u128>,
    {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: T) {
            self.assign(self.value().shr(rhs))
        }
    }
    impl ShrAssign for Ou128 {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl ShrAssign<&Ou128> for Ou128 {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl Shr<Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shr(self, rhs: Ou128) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shr(self, rhs: Ou128) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shr(self, rhs: Ou128) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shr(self, rhs: &Ou128) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shr(self, rhs: &Ou128) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shr(self, rhs: &Ou128) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shr(self, rhs: &mut Ou128) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shr(self, rhs: &mut Ou128) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shr(self, rhs: &mut Ou128) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shr(self, rhs: u128) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shr(self, rhs: u128) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shr(self, rhs: u128) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<&u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shr(self, rhs: &u128) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shr(self, rhs: &u128) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shr(self, rhs: &u128) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shr(self, rhs: &mut u128) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shr(self, rhs: &mut u128) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn shr(self, rhs: &mut u128) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl<T> BitAndAssign<T> for Ou128
    where
        u128: BitAnd<T, Output = u128>,
    {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: T) {
            self.assign(self.value().bitand(rhs))
        }
    }
    impl BitAndAssign for Ou128 {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAndAssign<&Ou128> for Ou128 {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAnd<Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitand(self, rhs: Ou128) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitand(self, rhs: Ou128) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitand(self, rhs: Ou128) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitand(self, rhs: &Ou128) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitand(self, rhs: &Ou128) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitand(self, rhs: &Ou128) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitand(self, rhs: &mut Ou128) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitand(self, rhs: &mut Ou128) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitand(self, rhs: &mut Ou128) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitand(self, rhs: u128) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitand(self, rhs: u128) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitand(self, rhs: u128) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<&u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitand(self, rhs: &u128) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitand(self, rhs: &u128) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitand(self, rhs: &u128) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitand(self, rhs: &mut u128) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitand(self, rhs: &mut u128) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitand(self, rhs: &mut u128) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl<T> BitOrAssign<T> for Ou128
    where
        u128: BitOr<T, Output = u128>,
    {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitor(rhs))
        }
    }
    impl BitOrAssign for Ou128 {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOrAssign<&Ou128> for Ou128 {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOr<Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitor(self, rhs: Ou128) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitor(self, rhs: Ou128) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitor(self, rhs: Ou128) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitor(self, rhs: &Ou128) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitor(self, rhs: &Ou128) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitor(self, rhs: &Ou128) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitor(self, rhs: &mut Ou128) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitor(self, rhs: &mut Ou128) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitor(self, rhs: &mut Ou128) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitor(self, rhs: u128) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitor(self, rhs: u128) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitor(self, rhs: u128) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<&u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitor(self, rhs: &u128) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitor(self, rhs: &u128) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitor(self, rhs: &u128) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitor(self, rhs: &mut u128) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitor(self, rhs: &mut u128) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitor(self, rhs: &mut u128) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl<T> BitXorAssign<T> for Ou128
    where
        u128: BitXor<T, Output = u128>,
    {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitxor(rhs))
        }
    }
    impl BitXorAssign for Ou128 {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXorAssign<&Ou128> for Ou128 {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXor<Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitxor(self, rhs: Ou128) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitxor(self, rhs: Ou128) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitxor(self, rhs: Ou128) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitxor(self, rhs: &Ou128) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitxor(self, rhs: &Ou128) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitxor(self, rhs: &Ou128) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Ou128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Ou128) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Ou128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Ou128) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Ou128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Ou128) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitxor(self, rhs: u128) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitxor(self, rhs: u128) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitxor(self, rhs: u128) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<&u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitxor(self, rhs: &u128) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitxor(self, rhs: &u128) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitxor(self, rhs: &u128) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut u128> for Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitxor(self, rhs: &mut u128) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut u128> for &Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitxor(self, rhs: &mut u128) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut u128> for &mut Ou128 {
        type Output = u128;
        #[inline(always)]
        fn bitxor(self, rhs: &mut u128) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl std::cmp::PartialEq for Ou128 {
        fn eq(&self, rhs: &Self) -> bool {
            self.value() == rhs.value()
        }
        fn ne(&self, rhs: &Self) -> bool {
            self.value() != rhs.value()
        }
    }
    impl std::cmp::Eq for Ou128 {}
    impl std::cmp::PartialEq<u128> for Ou128 {
        fn eq(&self, rhs: &u128) -> bool {
            self.value() == *rhs
        }
    }
    impl std::cmp::PartialEq<Ou128> for u128 {
        fn eq(&self, rhs: &Ou128) -> bool {
            *self == rhs.value()
        }
    }
    impl std::cmp::PartialOrd for Ou128 {
        fn partial_cmp(&self, rhs: &Self) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Self) -> bool {
            self.value() < rhs.value()
        }
        fn le(&self, rhs: &Self) -> bool {
            self.value() <= rhs.value()
        }
        fn gt(&self, rhs: &Self) -> bool {
            self.value() > rhs.value()
        }
        fn ge(&self, rhs: &Self) -> bool {
            self.value() >= rhs.value()
        }
    }
    impl std::cmp::PartialOrd<u128> for Ou128 {
        fn partial_cmp(&self, rhs: &u128) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(rhs)
        }
        fn lt(&self, rhs: &u128) -> bool {
            self.value() < *rhs
        }
        fn le(&self, rhs: &u128) -> bool {
            self.value() <= *rhs
        }
        fn gt(&self, rhs: &u128) -> bool {
            self.value() > *rhs
        }
        fn ge(&self, rhs: &u128) -> bool {
            self.value() >= *rhs
        }
    }
    impl std::cmp::PartialOrd<Ou128> for u128 {
        fn partial_cmp(&self, rhs: &Ou128) -> Option<std::cmp::Ordering> {
            self.partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Ou128) -> bool {
            *self < rhs.value()
        }
        fn le(&self, rhs: &Ou128) -> bool {
            *self <= rhs.value()
        }
        fn gt(&self, rhs: &Ou128) -> bool {
            *self > rhs.value()
        }
        fn ge(&self, rhs: &Ou128) -> bool {
            *self >= rhs.value()
        }
    }
    impl std::cmp::Ord for Ou128 {
        fn cmp(&self, rhs: &Self) -> std::cmp::Ordering {
            self.value().cmp(&rhs.value())
        }
    }
}
pub use oeu128::{Ou128, Eu128};
pub mod oeusize {
    use std::ops::*;
    use crate::custom_ops::{CustomInitialize, CustomAssign};
    static MAGIC: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(
        (7895123i128 | (7895123i128 << 60)) as usize,
    );
    ///Eusize is the basic storage unit of Ousize
    /// it would prevent Cheat Engine from figure out what is changed, thus stop Cheat Engine
    /// modify the value.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub enum Eusize {
        SS(usize, usize),
        SC(usize, Ousize),
        CS(Ousize, usize),
        CC(Ousize, Ousize),
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Eusize {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            match self {
                Self::SS(__self_0, __self_1) => {
                    Eusize::SS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    Eusize::SC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    Eusize::CS(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    Eusize::CC(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Eusize {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            match self {
                Self::SS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::SC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "SC",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CS(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CS",
                        __self_0,
                        &__self_1,
                    )
                }
                Self::CC(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "CC",
                        __self_0,
                        &__self_1,
                    )
                }
            }
        }
    }
    ///Ousize is the obfuscate version of usize
    /// it acts quite like the original primitive type, but will prevent most Cheat Engine user
    /// from modifying it unless they are very familar with both Rust program and your code.
    /// # Warning:
    /// This might be a quite early version, all the `pub` flag may be changed in the future
    /// since its performance is 100x slower than using the primitive type
    /// for 0.1.0 users, please do not update to 0.2.x since that could be a breaking change.
    /// Do not feel surprise if you find the version number become 0.1.3511
    pub struct Ousize {
        pub status: usize,
        pub val: Box<Eusize>,
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Ousize {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            Ousize {
                status: ::core::clone::Clone::clone(&self.status),
                val: ::core::clone::Clone::clone(&self.val),
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Ousize {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(
                f,
                "Ousize status val",
                &self.status,
                &&self.val,
            )
        }
    }
    impl Eusize {
        fn _magic() -> usize {
            let a = ();
            &a as *const () as usize
        }
        fn magic() -> usize {
            use std::sync::atomic::Ordering::Relaxed;
            let c = MAGIC.load(Relaxed);
            let next = c.wrapping_mul(c.wrapping_add(1)).wrapping_mul(6).wrapping_add(1);
            let next = if next == c { Self::_magic() as usize } else { next };
            MAGIC.store(next, Relaxed);
            c as usize
        }
        #[inline(always)]
        fn new_basic(val: usize) -> Self {
            let m = Self::magic().wrapping_mul(val);
            Self::SS(m, val ^ m)
        }
        #[inline(always)]
        fn new_sc(val: usize, c2: Ousize) -> Self {
            Self::SC(val ^ c2.value(), c2)
        }
        #[inline(always)]
        fn new_cs(mut val: usize, c1: Ousize) -> Self {
            val ^= c1.value();
            Self::CS(c1, val)
        }
        #[inline(always)]
        fn new_cc(c1: Ousize, c2: Ousize) -> Self {
            Self::CC(c1, c2)
        }
        #[inline(always)]
        fn value(&self) -> usize {
            match self {
                Self::SS(a, b) => a ^ b,
                Self::SC(a, b) => a ^ b.value(),
                Self::CS(a, b) => a.value() ^ b,
                Self::CC(a, b) => a.value() ^ b.value(),
            }
        }
    }
    impl Ousize {
        pub const MAGIC: usize = (7895123i128 | (7895123i128 << 60)) as usize;
        #[inline(always)]
        pub fn new_basic(val: usize) -> Self {
            let m = Eusize::magic() ^ val;
            Self {
                status: m ^ val,
                val: Box::new(Eusize::new_basic(val)),
            }
        }
        #[inline(always)]
        pub fn new_cs(val: usize, c1: Self) -> Self {
            let m = Eusize::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Eusize::new_cs(val, c1)),
            }
        }
        #[inline(always)]
        pub fn new_sc(val: usize, c2: Self) -> Self {
            let m = Eusize::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(Eusize::new_sc(val, c2)),
            }
        }
        #[inline(always)]
        pub fn new(val: usize) -> Self {
            let m = Eusize::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(
                    Eusize::new_cc(Self::new_basic(val ^ m), Self::new_basic(m)),
                ),
            }
        }
        #[inline(always)]
        pub fn new_cssc(val: usize) -> Self {
            let m = Eusize::magic() ^ Self::MAGIC;
            Self {
                status: m ^ val,
                val: Box::new(
                    Eusize::new_cc(
                        Self::new_cs(val ^ m, Self::new_basic(m ^ val ^ Self::MAGIC)),
                        Self::new_sc(m, Self::new_basic(val ^ Self::MAGIC)),
                    ),
                ),
            }
        }
        #[inline(always)]
        pub fn from_raw(tuple: (usize, Eusize)) -> Self {
            Self {
                status: tuple.0,
                val: Box::new(tuple.1),
            }
        }
        #[inline(always)]
        pub fn into_raw(self) -> (usize, Eusize) {
            (self.status, *self.val)
        }
        #[inline(always)]
        pub fn value(&self) -> usize {
            self.val.value()
        }
        pub fn assign(&mut self, mut val: usize) {
            if self.status & 31 == 0 {
                let tmp = 3511 as usize + self.value().wrapping_mul(Self::MAGIC);
                self.status += tmp & (-32i128) as usize;
                val ^= self.value() ^ tmp;
                match *self.val {
                    Eusize::SS(ref mut a, ref mut b) => {
                        *a ^= val;
                        *b ^= tmp;
                    }
                    Eusize::SC(ref mut a, ref mut b)
                    | Eusize::CS(ref mut b, ref mut a) => {
                        *a ^= val;
                        b.assign(tmp ^ b.value())
                    }
                    Eusize::CC(ref mut a, ref mut b) => {
                        a.assign(val ^ a.value());
                        b.assign(tmp ^ b.value())
                    }
                }
            } else {
                val ^= self.value();
                if self.status & 32 == 0 {
                    match *self.val {
                        Eusize::SS(ref mut a, _) | Eusize::SC(ref mut a, _) => *a ^= val,
                        Eusize::CS(ref mut a, _) | Eusize::CC(ref mut a, _) => {
                            a.assign(val ^ a.value())
                        }
                    }
                } else {
                    match *self.val {
                        Eusize::SS(_, ref mut a) | Eusize::CS(_, ref mut a) => *a ^= val,
                        Eusize::SC(_, ref mut a) | Eusize::CC(_, ref mut a) => {
                            a.assign(val ^ a.value())
                        }
                    }
                }
            }
            self.status += Self::MAGIC;
        }
    }
    impl std::fmt::Display for Ousize {
        #[inline(always)]
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
            self.value().fmt(f)
        }
    }
    impl CustomAssign<usize> for Ousize {
        #[inline(always)]
        fn custom_assign(&mut self, rhs: usize) {
            self.assign(rhs);
        }
    }
    impl CustomInitialize<usize> for Ousize {
        #[inline(always)]
        fn custom_initialize(rhs: usize) -> Self {
            Self::new(rhs)
        }
    }
    default impl<T: Into<usize>> CustomAssign<T> for Ousize {
        #[inline(always)]
        default fn custom_assign(&mut self, rhs: T) {
            self.assign(rhs.into());
        }
    }
    default impl<T: Into<usize>> CustomInitialize<T> for Ousize {
        #[inline(always)]
        default fn custom_initialize(rhs: T) -> Self {
            Self::new(rhs.into())
        }
    }
    impl<T> AddAssign<T> for Ousize
    where
        usize: Add<T, Output = usize>,
    {
        #[inline(always)]
        fn add_assign(&mut self, rhs: T) {
            self.assign(self.value().add(rhs))
        }
    }
    impl AddAssign for Ousize {
        #[inline(always)]
        fn add_assign(&mut self, rhs: Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl AddAssign<&Ousize> for Ousize {
        #[inline(always)]
        fn add_assign(&mut self, rhs: &Self) {
            self.assign(self.value().add(rhs.value()))
        }
    }
    impl Add<Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn add(self, rhs: Ousize) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn add(self, rhs: Ousize) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn add(self, rhs: Ousize) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn add(self, rhs: &Ousize) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn add(self, rhs: &Ousize) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn add(self, rhs: &Ousize) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn add(self, rhs: &mut Ousize) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn add(self, rhs: &mut Ousize) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<&mut Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn add(self, rhs: &mut Ousize) -> Self::Output {
            self.value().add(rhs.value())
        }
    }
    impl Add<usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn add(self, rhs: usize) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn add(self, rhs: usize) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn add(self, rhs: usize) -> Self::Output {
            self.value().add(rhs)
        }
    }
    impl Add<&usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn add(self, rhs: &usize) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn add(self, rhs: &usize) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn add(self, rhs: &usize) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn add(self, rhs: &mut usize) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn add(self, rhs: &mut usize) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl Add<&mut usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn add(self, rhs: &mut usize) -> Self::Output {
            self.value().add(*rhs)
        }
    }
    impl<T> SubAssign<T> for Ousize
    where
        usize: Sub<T, Output = usize>,
    {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: T) {
            self.assign(self.value().sub(rhs))
        }
    }
    impl SubAssign for Ousize {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl SubAssign<&Ousize> for Ousize {
        #[inline(always)]
        fn sub_assign(&mut self, rhs: &Self) {
            self.assign(self.value().sub(rhs.value()))
        }
    }
    impl Sub<Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn sub(self, rhs: Ousize) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn sub(self, rhs: Ousize) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn sub(self, rhs: Ousize) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn sub(self, rhs: &Ousize) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn sub(self, rhs: &Ousize) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn sub(self, rhs: &Ousize) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn sub(self, rhs: &mut Ousize) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn sub(self, rhs: &mut Ousize) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<&mut Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn sub(self, rhs: &mut Ousize) -> Self::Output {
            self.value().sub(rhs.value())
        }
    }
    impl Sub<usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn sub(self, rhs: usize) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn sub(self, rhs: usize) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn sub(self, rhs: usize) -> Self::Output {
            self.value().sub(rhs)
        }
    }
    impl Sub<&usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn sub(self, rhs: &usize) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn sub(self, rhs: &usize) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn sub(self, rhs: &usize) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn sub(self, rhs: &mut usize) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn sub(self, rhs: &mut usize) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl Sub<&mut usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn sub(self, rhs: &mut usize) -> Self::Output {
            self.value().sub(*rhs)
        }
    }
    impl<T> MulAssign<T> for Ousize
    where
        usize: Mul<T, Output = usize>,
    {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: T) {
            self.assign(self.value().mul(rhs))
        }
    }
    impl MulAssign for Ousize {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl MulAssign<&Ousize> for Ousize {
        #[inline(always)]
        fn mul_assign(&mut self, rhs: &Self) {
            self.assign(self.value().mul(rhs.value()))
        }
    }
    impl Mul<Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn mul(self, rhs: Ousize) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn mul(self, rhs: Ousize) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn mul(self, rhs: Ousize) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn mul(self, rhs: &Ousize) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn mul(self, rhs: &Ousize) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn mul(self, rhs: &Ousize) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn mul(self, rhs: &mut Ousize) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn mul(self, rhs: &mut Ousize) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<&mut Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn mul(self, rhs: &mut Ousize) -> Self::Output {
            self.value().mul(rhs.value())
        }
    }
    impl Mul<usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn mul(self, rhs: usize) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn mul(self, rhs: usize) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn mul(self, rhs: usize) -> Self::Output {
            self.value().mul(rhs)
        }
    }
    impl Mul<&usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn mul(self, rhs: &usize) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn mul(self, rhs: &usize) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn mul(self, rhs: &usize) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn mul(self, rhs: &mut usize) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn mul(self, rhs: &mut usize) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl Mul<&mut usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn mul(self, rhs: &mut usize) -> Self::Output {
            self.value().mul(*rhs)
        }
    }
    impl<T> DivAssign<T> for Ousize
    where
        usize: Div<T, Output = usize>,
    {
        #[inline(always)]
        fn div_assign(&mut self, rhs: T) {
            self.assign(self.value().div(rhs))
        }
    }
    impl DivAssign for Ousize {
        #[inline(always)]
        fn div_assign(&mut self, rhs: Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl DivAssign<&Ousize> for Ousize {
        #[inline(always)]
        fn div_assign(&mut self, rhs: &Self) {
            self.assign(self.value().div(rhs.value()))
        }
    }
    impl Div<Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn div(self, rhs: Ousize) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn div(self, rhs: Ousize) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn div(self, rhs: Ousize) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn div(self, rhs: &Ousize) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn div(self, rhs: &Ousize) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn div(self, rhs: &Ousize) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn div(self, rhs: &mut Ousize) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn div(self, rhs: &mut Ousize) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<&mut Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn div(self, rhs: &mut Ousize) -> Self::Output {
            self.value().div(rhs.value())
        }
    }
    impl Div<usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn div(self, rhs: usize) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn div(self, rhs: usize) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn div(self, rhs: usize) -> Self::Output {
            self.value().div(rhs)
        }
    }
    impl Div<&usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn div(self, rhs: &usize) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn div(self, rhs: &usize) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn div(self, rhs: &usize) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn div(self, rhs: &mut usize) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn div(self, rhs: &mut usize) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl Div<&mut usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn div(self, rhs: &mut usize) -> Self::Output {
            self.value().div(*rhs)
        }
    }
    impl<T> RemAssign<T> for Ousize
    where
        usize: Rem<T, Output = usize>,
    {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: T) {
            self.assign(self.value().rem(rhs))
        }
    }
    impl RemAssign for Ousize {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl RemAssign<&Ousize> for Ousize {
        #[inline(always)]
        fn rem_assign(&mut self, rhs: &Self) {
            self.assign(self.value().rem(rhs.value()))
        }
    }
    impl Rem<Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn rem(self, rhs: Ousize) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn rem(self, rhs: Ousize) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn rem(self, rhs: Ousize) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn rem(self, rhs: &Ousize) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn rem(self, rhs: &Ousize) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn rem(self, rhs: &Ousize) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn rem(self, rhs: &mut Ousize) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn rem(self, rhs: &mut Ousize) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<&mut Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn rem(self, rhs: &mut Ousize) -> Self::Output {
            self.value().rem(rhs.value())
        }
    }
    impl Rem<usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn rem(self, rhs: usize) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn rem(self, rhs: usize) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn rem(self, rhs: usize) -> Self::Output {
            self.value().rem(rhs)
        }
    }
    impl Rem<&usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn rem(self, rhs: &usize) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn rem(self, rhs: &usize) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn rem(self, rhs: &usize) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn rem(self, rhs: &mut usize) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn rem(self, rhs: &mut usize) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl Rem<&mut usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn rem(self, rhs: &mut usize) -> Self::Output {
            self.value().rem(*rhs)
        }
    }
    impl<T> ShlAssign<T> for Ousize
    where
        usize: Shl<T, Output = usize>,
    {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: T) {
            self.assign(self.value().shl(rhs))
        }
    }
    impl ShlAssign for Ousize {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl ShlAssign<&Ousize> for Ousize {
        #[inline(always)]
        fn shl_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shl(rhs.value()))
        }
    }
    impl Shl<Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn shl(self, rhs: Ousize) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn shl(self, rhs: Ousize) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn shl(self, rhs: Ousize) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn shl(self, rhs: &Ousize) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn shl(self, rhs: &Ousize) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn shl(self, rhs: &Ousize) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn shl(self, rhs: &mut Ousize) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn shl(self, rhs: &mut Ousize) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<&mut Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn shl(self, rhs: &mut Ousize) -> Self::Output {
            self.value().shl(rhs.value())
        }
    }
    impl Shl<usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn shl(self, rhs: usize) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn shl(self, rhs: usize) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn shl(self, rhs: usize) -> Self::Output {
            self.value().shl(rhs)
        }
    }
    impl Shl<&usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn shl(self, rhs: &usize) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn shl(self, rhs: &usize) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn shl(self, rhs: &usize) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn shl(self, rhs: &mut usize) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn shl(self, rhs: &mut usize) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl Shl<&mut usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn shl(self, rhs: &mut usize) -> Self::Output {
            self.value().shl(*rhs)
        }
    }
    impl<T> ShrAssign<T> for Ousize
    where
        usize: Shr<T, Output = usize>,
    {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: T) {
            self.assign(self.value().shr(rhs))
        }
    }
    impl ShrAssign for Ousize {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl ShrAssign<&Ousize> for Ousize {
        #[inline(always)]
        fn shr_assign(&mut self, rhs: &Self) {
            self.assign(self.value().shr(rhs.value()))
        }
    }
    impl Shr<Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn shr(self, rhs: Ousize) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn shr(self, rhs: Ousize) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn shr(self, rhs: Ousize) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn shr(self, rhs: &Ousize) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn shr(self, rhs: &Ousize) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn shr(self, rhs: &Ousize) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn shr(self, rhs: &mut Ousize) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn shr(self, rhs: &mut Ousize) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<&mut Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn shr(self, rhs: &mut Ousize) -> Self::Output {
            self.value().shr(rhs.value())
        }
    }
    impl Shr<usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn shr(self, rhs: usize) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn shr(self, rhs: usize) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn shr(self, rhs: usize) -> Self::Output {
            self.value().shr(rhs)
        }
    }
    impl Shr<&usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn shr(self, rhs: &usize) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn shr(self, rhs: &usize) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn shr(self, rhs: &usize) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn shr(self, rhs: &mut usize) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn shr(self, rhs: &mut usize) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl Shr<&mut usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn shr(self, rhs: &mut usize) -> Self::Output {
            self.value().shr(*rhs)
        }
    }
    impl<T> BitAndAssign<T> for Ousize
    where
        usize: BitAnd<T, Output = usize>,
    {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: T) {
            self.assign(self.value().bitand(rhs))
        }
    }
    impl BitAndAssign for Ousize {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAndAssign<&Ousize> for Ousize {
        #[inline(always)]
        fn bitand_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitand(rhs.value()))
        }
    }
    impl BitAnd<Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitand(self, rhs: Ousize) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitand(self, rhs: Ousize) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitand(self, rhs: Ousize) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitand(self, rhs: &Ousize) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitand(self, rhs: &Ousize) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitand(self, rhs: &Ousize) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitand(self, rhs: &mut Ousize) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitand(self, rhs: &mut Ousize) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<&mut Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitand(self, rhs: &mut Ousize) -> Self::Output {
            self.value().bitand(rhs.value())
        }
    }
    impl BitAnd<usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitand(self, rhs: usize) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitand(self, rhs: usize) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitand(self, rhs: usize) -> Self::Output {
            self.value().bitand(rhs)
        }
    }
    impl BitAnd<&usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitand(self, rhs: &usize) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitand(self, rhs: &usize) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitand(self, rhs: &usize) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitand(self, rhs: &mut usize) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitand(self, rhs: &mut usize) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl BitAnd<&mut usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitand(self, rhs: &mut usize) -> Self::Output {
            self.value().bitand(*rhs)
        }
    }
    impl<T> BitOrAssign<T> for Ousize
    where
        usize: BitOr<T, Output = usize>,
    {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitor(rhs))
        }
    }
    impl BitOrAssign for Ousize {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOrAssign<&Ousize> for Ousize {
        #[inline(always)]
        fn bitor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitor(rhs.value()))
        }
    }
    impl BitOr<Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitor(self, rhs: Ousize) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitor(self, rhs: Ousize) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitor(self, rhs: Ousize) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitor(self, rhs: &Ousize) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitor(self, rhs: &Ousize) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitor(self, rhs: &Ousize) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitor(self, rhs: &mut Ousize) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitor(self, rhs: &mut Ousize) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<&mut Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitor(self, rhs: &mut Ousize) -> Self::Output {
            self.value().bitor(rhs.value())
        }
    }
    impl BitOr<usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitor(self, rhs: usize) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitor(self, rhs: usize) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitor(self, rhs: usize) -> Self::Output {
            self.value().bitor(rhs)
        }
    }
    impl BitOr<&usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitor(self, rhs: &usize) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitor(self, rhs: &usize) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitor(self, rhs: &usize) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitor(self, rhs: &mut usize) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitor(self, rhs: &mut usize) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl BitOr<&mut usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitor(self, rhs: &mut usize) -> Self::Output {
            self.value().bitor(*rhs)
        }
    }
    impl<T> BitXorAssign<T> for Ousize
    where
        usize: BitXor<T, Output = usize>,
    {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: T) {
            self.assign(self.value().bitxor(rhs))
        }
    }
    impl BitXorAssign for Ousize {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXorAssign<&Ousize> for Ousize {
        #[inline(always)]
        fn bitxor_assign(&mut self, rhs: &Self) {
            self.assign(self.value().bitxor(rhs.value()))
        }
    }
    impl BitXor<Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitxor(self, rhs: Ousize) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitxor(self, rhs: Ousize) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitxor(self, rhs: Ousize) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitxor(self, rhs: &Ousize) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitxor(self, rhs: &Ousize) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitxor(self, rhs: &Ousize) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Ousize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Ousize) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Ousize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Ousize) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<&mut Ousize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitxor(self, rhs: &mut Ousize) -> Self::Output {
            self.value().bitxor(rhs.value())
        }
    }
    impl BitXor<usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitxor(self, rhs: usize) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitxor(self, rhs: usize) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitxor(self, rhs: usize) -> Self::Output {
            self.value().bitxor(rhs)
        }
    }
    impl BitXor<&usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitxor(self, rhs: &usize) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitxor(self, rhs: &usize) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitxor(self, rhs: &usize) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut usize> for Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitxor(self, rhs: &mut usize) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut usize> for &Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitxor(self, rhs: &mut usize) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl BitXor<&mut usize> for &mut Ousize {
        type Output = usize;
        #[inline(always)]
        fn bitxor(self, rhs: &mut usize) -> Self::Output {
            self.value().bitxor(*rhs)
        }
    }
    impl std::cmp::PartialEq for Ousize {
        fn eq(&self, rhs: &Self) -> bool {
            self.value() == rhs.value()
        }
        fn ne(&self, rhs: &Self) -> bool {
            self.value() != rhs.value()
        }
    }
    impl std::cmp::Eq for Ousize {}
    impl std::cmp::PartialEq<usize> for Ousize {
        fn eq(&self, rhs: &usize) -> bool {
            self.value() == *rhs
        }
    }
    impl std::cmp::PartialEq<Ousize> for usize {
        fn eq(&self, rhs: &Ousize) -> bool {
            *self == rhs.value()
        }
    }
    impl std::cmp::PartialOrd for Ousize {
        fn partial_cmp(&self, rhs: &Self) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Self) -> bool {
            self.value() < rhs.value()
        }
        fn le(&self, rhs: &Self) -> bool {
            self.value() <= rhs.value()
        }
        fn gt(&self, rhs: &Self) -> bool {
            self.value() > rhs.value()
        }
        fn ge(&self, rhs: &Self) -> bool {
            self.value() >= rhs.value()
        }
    }
    impl std::cmp::PartialOrd<usize> for Ousize {
        fn partial_cmp(&self, rhs: &usize) -> Option<std::cmp::Ordering> {
            self.value().partial_cmp(rhs)
        }
        fn lt(&self, rhs: &usize) -> bool {
            self.value() < *rhs
        }
        fn le(&self, rhs: &usize) -> bool {
            self.value() <= *rhs
        }
        fn gt(&self, rhs: &usize) -> bool {
            self.value() > *rhs
        }
        fn ge(&self, rhs: &usize) -> bool {
            self.value() >= *rhs
        }
    }
    impl std::cmp::PartialOrd<Ousize> for usize {
        fn partial_cmp(&self, rhs: &Ousize) -> Option<std::cmp::Ordering> {
            self.partial_cmp(&rhs.value())
        }
        fn lt(&self, rhs: &Ousize) -> bool {
            *self < rhs.value()
        }
        fn le(&self, rhs: &Ousize) -> bool {
            *self <= rhs.value()
        }
        fn gt(&self, rhs: &Ousize) -> bool {
            *self > rhs.value()
        }
        fn ge(&self, rhs: &Ousize) -> bool {
            *self >= rhs.value()
        }
    }
    impl std::cmp::Ord for Ousize {
        fn cmp(&self, rhs: &Self) -> std::cmp::Ordering {
            self.value().cmp(&rhs.value())
        }
    }
}
pub use oeusize::{Ousize, Eusize};
mod tests {
    use crate::*;
    extern crate test;
    #[rustc_test_marker = "tests::it_works"]
    #[doc(hidden)]
    pub static it_works: test::TestDescAndFn = test::TestDescAndFn {
        desc: test::TestDesc {
            name: test::StaticTestName("tests::it_works"),
            ignore: false,
            ignore_message: ::core::option::Option::None,
            source_file: "src/lib.rs",
            start_line: 396usize,
            start_col: 8usize,
            end_line: 396usize,
            end_col: 16usize,
            compile_fail: false,
            no_run: false,
            should_panic: test::ShouldPanic::No,
            test_type: test::TestType::UnitTest,
        },
        testfn: test::StaticTestFn(
            #[coverage(off)]
            || test::assert_test_result(it_works()),
        ),
    };
    fn it_works() {
        if !(&Ou128::from_raw((1, Eu128::SS(1, 2))) + Ou8::new(4).value() as u128 == 7) {
            ::core::panicking::panic(
                "assertion failed: &Ou128::from_raw((1, Eu128::SS(1, 2))) + Ou8::new(4).value() as u128 == 7",
            )
        }
        if !(0u8 - Ou8::new(4).value() > 0) {
            ::core::panicking::panic("assertion failed: 0u8 - Ou8::new(4).value() > 0")
        }
        {
            match (
                &{
                    let _a = 1;
                    let mut a: i32 = CustomInitialize::custom_initialize(0);
                    a += 1;
                    {
                        match (&1, &a) {
                            (left_val, right_val) => {
                                if !(*left_val == *right_val) {
                                    let kind = ::core::panicking::AssertKind::Eq;
                                    ::core::panicking::assert_failed(
                                        kind,
                                        &*left_val,
                                        &*right_val,
                                        ::core::option::Option::None,
                                    );
                                }
                            }
                        }
                    }
                    for i in 0i32..1 {
                        let j: i32 = CustomInitialize::custom_initialize(3);
                        {
                            match (&2, &(j - a + i)) {
                                (left_val, right_val) => {
                                    if !(*left_val == *right_val) {
                                        let kind = ::core::panicking::AssertKind::Eq;
                                        ::core::panicking::assert_failed(
                                            kind,
                                            &*left_val,
                                            &*right_val,
                                            ::core::option::Option::None,
                                        );
                                    }
                                }
                            }
                        };
                    }
                    a.custom_assign(2);
                    if a == 2 {
                        let j: i32 = CustomInitialize::custom_initialize(1);
                        {
                            match (&3, &(a + j)) {
                                (left_val, right_val) => {
                                    if !(*left_val == *right_val) {
                                        let kind = ::core::panicking::AssertKind::Eq;
                                        ::core::panicking::assert_failed(
                                            kind,
                                            &*left_val,
                                            &*right_val,
                                            ::core::option::Option::None,
                                        );
                                    }
                                }
                            }
                        };
                    }
                    a.custom_assign(6i32);
                    if a == 1i32 {
                    } else {
                        let j: i32 = CustomInitialize::custom_initialize(2);
                        {
                            match (&4, &(a - j)) {
                                (left_val, right_val) => {
                                    if !(*left_val == *right_val) {
                                        let kind = ::core::panicking::AssertKind::Eq;
                                        ::core::panicking::assert_failed(
                                            kind,
                                            &*left_val,
                                            &*right_val,
                                            ::core::option::Option::None,
                                        );
                                    }
                                }
                            }
                        };
                    }
                    while a != 1 {
                        a = CustomInitialize::custom_initialize(1);
                        {
                            match (&a, &1) {
                                (left_val, right_val) => {
                                    if !(*left_val == *right_val) {
                                        let kind = ::core::panicking::AssertKind::Eq;
                                        ::core::panicking::assert_failed(
                                            kind,
                                            &*left_val,
                                            &*right_val,
                                            ::core::option::Option::None,
                                        );
                                    }
                                }
                            }
                        };
                    }
                    let res = loop {
                        {
                            match (&6, &(a + 5)) {
                                (left_val, right_val) => {
                                    if !(*left_val == *right_val) {
                                        let kind = ::core::panicking::AssertKind::Eq;
                                        ::core::panicking::assert_failed(
                                            kind,
                                            &*left_val,
                                            &*right_val,
                                            ::core::option::Option::None,
                                        );
                                    }
                                }
                            }
                        }
                        break {
                            let b: Oi32 = CustomInitialize::custom_initialize(7);
                            {
                                match (&7, &b.value()) {
                                    (left_val, right_val) => {
                                        if !(*left_val == *right_val) {
                                            let kind = ::core::panicking::AssertKind::Eq;
                                            ::core::panicking::assert_failed(
                                                kind,
                                                &*left_val,
                                                &*right_val,
                                                ::core::option::Option::None,
                                            );
                                        }
                                    }
                                }
                            };
                            b
                        };
                    };
                    {
                        match (&8, &(a + res.value())) {
                            (left_val, right_val) => {
                                if !(*left_val == *right_val) {
                                    let kind = ::core::panicking::AssertKind::Eq;
                                    ::core::panicking::assert_failed(
                                        kind,
                                        &*left_val,
                                        &*right_val,
                                        ::core::option::Option::None,
                                    );
                                }
                            }
                        }
                    }
                    res.custom_assign(-a);
                    {
                        match (&0, &(a + res.value())) {
                            (left_val, right_val) => {
                                if !(*left_val == *right_val) {
                                    let kind = ::core::panicking::AssertKind::Eq;
                                    ::core::panicking::assert_failed(
                                        kind,
                                        &*left_val,
                                        &*right_val,
                                        ::core::option::Option::None,
                                    );
                                }
                            }
                        }
                    }
                    3
                },
                &3,
            ) {
                (left_val, right_val) => {
                    if !(*left_val == *right_val) {
                        let kind = ::core::panicking::AssertKind::Eq;
                        ::core::panicking::assert_failed(
                            kind,
                            &*left_val,
                            &*right_val,
                            ::core::option::Option::None,
                        );
                    }
                }
            }
        };
    }
}
extern crate test;
#[rustc_main]
#[coverage(off)]
#[doc(hidden)]
pub fn main() -> test::ExitCode {
    test::test_main_env_args(&[&it_works])
}

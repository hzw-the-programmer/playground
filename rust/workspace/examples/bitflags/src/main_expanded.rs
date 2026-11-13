#![feature(prelude_import)]
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use bitflags::bitflags;
pub struct Flags(<Flags as ::bitflags::__private::PublicFlags>::Internal);
#[allow(
    dead_code,
    deprecated,
    unused_doc_comments,
    unused_attributes,
    unused_mut,
    unused_imports,
    non_upper_case_globals,
    clippy::min_ident_chars,
    clippy::assign_op_pattern,
    clippy::indexing_slicing,
    clippy::same_name_method,
    clippy::iter_without_into_iter,
)]
impl Flags {
    pub const A: Self = Self::from_bits_retain(0b00000001);
    pub const B: Self = Self::from_bits_retain(0b00000010);
    pub const C: Self = Self::from_bits_retain(0b00000100);
}
#[allow(
    dead_code,
    deprecated,
    unused_doc_comments,
    unused_attributes,
    unused_mut,
    unused_imports,
    non_upper_case_globals,
    clippy::min_ident_chars,
    clippy::assign_op_pattern,
    clippy::indexing_slicing,
    clippy::same_name_method,
    clippy::iter_without_into_iter,
)]
impl ::bitflags::Flags for Flags {
    const FLAGS: &'static [::bitflags::Flag<Flags>] = {
        mod __bitflags_flag_names {
            #[allow(unused_imports)]
            use super::*;
            pub(super) const A: &'static str = "A";
            pub(super) const B: &'static str = "B";
            pub(super) const C: &'static str = "C";
        }
        &[
            { ::bitflags::Flag::new(__bitflags_flag_names::A, Flags::A) },
            { ::bitflags::Flag::new(__bitflags_flag_names::B, Flags::B) },
            { ::bitflags::Flag::new(__bitflags_flag_names::C, Flags::C) },
        ]
    };
    type Bits = u32;
    fn bits(&self) -> u32 {
        Flags::bits(self)
    }
    fn from_bits_retain(bits: u32) -> Flags {
        Flags::from_bits_retain(bits)
    }
    fn all_named() -> Flags {
        const ALL_NAMED: u32 = {
            let mut truncated = <u32 as ::bitflags::Bits>::EMPTY;
            let mut i = 0;
            {
                {
                    let flag = &<Flags as ::bitflags::Flags>::FLAGS[i];
                    if flag.is_named() {
                        truncated = truncated | flag.value().bits();
                    }
                    i += 1;
                }
            };
            {
                {
                    let flag = &<Flags as ::bitflags::Flags>::FLAGS[i];
                    if flag.is_named() {
                        truncated = truncated | flag.value().bits();
                    }
                    i += 1;
                }
            };
            {
                {
                    let flag = &<Flags as ::bitflags::Flags>::FLAGS[i];
                    if flag.is_named() {
                        truncated = truncated | flag.value().bits();
                    }
                    i += 1;
                }
            };
            let _ = i;
            truncated
        };
        Flags::from_bits_retain(ALL_NAMED)
    }
}
#[allow(
    dead_code,
    deprecated,
    unused_doc_comments,
    unused_attributes,
    unused_mut,
    unused_imports,
    non_upper_case_globals,
    clippy::min_ident_chars,
    clippy::assign_op_pattern,
    clippy::indexing_slicing,
    clippy::same_name_method,
    clippy::iter_without_into_iter,
)]
const _: () = {
    #[repr(transparent)]
    pub struct InternalBitFlags(u32);
    #[automatically_derived]
    #[doc(hidden)]
    unsafe impl ::core::clone::TrivialClone for InternalBitFlags {}
    #[automatically_derived]
    impl ::core::clone::Clone for InternalBitFlags {
        #[inline]
        fn clone(&self) -> InternalBitFlags {
            let _: ::core::clone::AssertParamIsClone<u32>;
            *self
        }
    }
    #[automatically_derived]
    impl ::core::marker::Copy for InternalBitFlags {}
    #[automatically_derived]
    impl ::core::marker::StructuralPartialEq for InternalBitFlags {}
    #[automatically_derived]
    impl ::core::cmp::PartialEq for InternalBitFlags {
        #[inline]
        fn eq(&self, other: &InternalBitFlags) -> bool {
            self.0 == other.0
        }
    }
    #[automatically_derived]
    impl ::core::cmp::Eq for InternalBitFlags {
        #[inline]
        #[doc(hidden)]
        #[coverage(off)]
        fn assert_fields_are_eq(&self) {
            let _: ::core::cmp::AssertParamIsEq<u32>;
        }
    }
    #[automatically_derived]
    impl ::core::cmp::PartialOrd for InternalBitFlags {
        #[inline]
        fn partial_cmp(
            &self,
            other: &InternalBitFlags,
        ) -> ::core::option::Option<::core::cmp::Ordering> {
            ::core::cmp::PartialOrd::partial_cmp(&self.0, &other.0)
        }
    }
    #[automatically_derived]
    impl ::core::cmp::Ord for InternalBitFlags {
        #[inline]
        fn cmp(&self, other: &InternalBitFlags) -> ::core::cmp::Ordering {
            ::core::cmp::Ord::cmp(&self.0, &other.0)
        }
    }
    #[automatically_derived]
    impl ::core::hash::Hash for InternalBitFlags {
        #[inline]
        fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) {
            ::core::hash::Hash::hash(&self.0, state)
        }
    }
    impl ::bitflags::__private::PublicFlags for Flags {
        type Primitive = u32;
        type Internal = InternalBitFlags;
    }
    impl ::bitflags::__private::core::default::Default for InternalBitFlags {
        #[inline]
        fn default() -> Self {
            InternalBitFlags::empty()
        }
    }
    impl ::bitflags::__private::core::fmt::Debug for InternalBitFlags {
        fn fmt(
            &self,
            f: &mut ::bitflags::__private::core::fmt::Formatter<'_>,
        ) -> ::bitflags::__private::core::fmt::Result {
            if self.is_empty() {
                f.write_fmt(format_args!("{0:#x}", <u32 as ::bitflags::Bits>::EMPTY))
            } else {
                ::bitflags::__private::core::fmt::Display::fmt(self, f)
            }
        }
    }
    impl ::bitflags::__private::core::fmt::Display for InternalBitFlags {
        fn fmt(
            &self,
            f: &mut ::bitflags::__private::core::fmt::Formatter<'_>,
        ) -> ::bitflags::__private::core::fmt::Result {
            ::bitflags::parser::to_writer(&Flags(*self), f)
        }
    }
    impl ::bitflags::__private::core::str::FromStr for InternalBitFlags {
        type Err = ::bitflags::parser::ParseError;
        fn from_str(
            s: &str,
        ) -> ::bitflags::__private::core::result::Result<Self, Self::Err> {
            ::bitflags::parser::from_str::<Flags>(s).map(|flags| flags.0)
        }
    }
    impl ::bitflags::__private::core::convert::AsRef<u32> for InternalBitFlags {
        fn as_ref(&self) -> &u32 {
            &self.0
        }
    }
    impl ::bitflags::__private::core::convert::From<u32> for InternalBitFlags {
        fn from(bits: u32) -> Self {
            Self::from_bits_retain(bits)
        }
    }
    impl InternalBitFlags {
        /// Get a flags value with all bits unset.
        #[inline]
        pub const fn empty() -> Self {
            Self(<u32 as ::bitflags::Bits>::EMPTY)
        }
        /// Get a flags value with all known bits set.
        #[inline]
        pub const fn all() -> Self {
            const ALL: InternalBitFlags = {
                let mut truncated = <u32 as ::bitflags::Bits>::EMPTY;
                let mut _i = 0;
                {
                    {
                        truncated
                            |= <Flags as ::bitflags::Flags>::FLAGS[_i].value().bits();
                        _i += 1;
                    }
                };
                {
                    {
                        truncated
                            |= <Flags as ::bitflags::Flags>::FLAGS[_i].value().bits();
                        _i += 1;
                    }
                };
                {
                    {
                        truncated
                            |= <Flags as ::bitflags::Flags>::FLAGS[_i].value().bits();
                        _i += 1;
                    }
                };
                InternalBitFlags(truncated)
            };
            ALL
        }
        /// Get the underlying bits value.
        ///
        /// The returned value is exactly the bits set in this flags value.
        #[inline]
        pub const fn bits(&self) -> u32 {
            self.0
        }
        /// Convert from a bits value.
        ///
        /// This method will return `None` if any unknown bits are set.
        #[inline]
        pub const fn from_bits(
            bits: u32,
        ) -> ::bitflags::__private::core::option::Option<Self> {
            let truncated = Self::from_bits_truncate(bits).0;
            if truncated == bits {
                ::bitflags::__private::core::option::Option::Some(Self(bits))
            } else {
                ::bitflags::__private::core::option::Option::None
            }
        }
        /// Convert from a bits value, unsetting any unknown bits.
        #[inline]
        pub const fn from_bits_truncate(bits: u32) -> Self {
            Self(bits & Self::all().0)
        }
        /// Convert from a bits value exactly.
        #[inline]
        pub const fn from_bits_retain(bits: u32) -> Self {
            Self(bits)
        }
        /// Get a flags value with the bits of a flag with the given name set.
        ///
        /// This method will return `None` if `name` is empty or doesn't
        /// correspond to any named flag.
        #[inline]
        pub fn from_name(
            name: &str,
        ) -> ::bitflags::__private::core::option::Option<Self> {
            mod __bitflags_flag_names {
                #[allow(unused_imports)]
                use super::*;
                pub(super) const A: &'static str = "A";
                pub(super) const B: &'static str = "B";
                pub(super) const C: &'static str = "C";
            }
            {
                {
                    if name == __bitflags_flag_names::A {
                        return ::bitflags::__private::core::option::Option::Some(
                            Self(Flags::A.bits()),
                        );
                    }
                };
            };
            {
                {
                    if name == __bitflags_flag_names::B {
                        return ::bitflags::__private::core::option::Option::Some(
                            Self(Flags::B.bits()),
                        );
                    }
                };
            };
            {
                {
                    if name == __bitflags_flag_names::C {
                        return ::bitflags::__private::core::option::Option::Some(
                            Self(Flags::C.bits()),
                        );
                    }
                };
            };
            let _ = name;
            ::bitflags::__private::core::option::Option::None
        }
        /// Whether all bits in `self` are unset.
        #[inline]
        pub const fn is_empty(&self) -> bool {
            self.0 == <u32 as ::bitflags::Bits>::EMPTY
        }
        /// Whether all known bits in this flags value are set.
        #[inline]
        pub const fn is_all(&self) -> bool {
            Self::all().0 | self.0 == self.0
        }
        /// Whether any set bits in `other` are also set in `self`.
        #[inline]
        pub const fn intersects(&self, other: Self) -> bool {
            self.0 & other.0 != <u32 as ::bitflags::Bits>::EMPTY
        }
        /// Whether all set bits in `other` are also set in `self`.
        #[inline]
        pub const fn contains(&self, other: Self) -> bool {
            self.0 & other.0 == other.0
        }
        /// The bitwise or (`|`) of the bits in `self` and `other`.
        #[inline]
        pub fn insert(&mut self, other: Self) {
            *self = Self(self.0).union(other);
        }
        /// The intersection of `self` with the complement of `other` (`&!`).
        ///
        /// This method is not equivalent to `self & !other` when `other` has unknown bits set.
        /// `remove` won't truncate `other`, but the `!` operator will.
        #[inline]
        pub fn remove(&mut self, other: Self) {
            *self = Self(self.0).difference(other);
        }
        /// The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
        #[inline]
        pub fn toggle(&mut self, other: Self) {
            *self = Self(self.0).symmetric_difference(other);
        }
        /// Call `insert` when `value` is `true` or `remove` when `value` is `false`.
        #[inline]
        pub fn set(&mut self, other: Self, value: bool) {
            if value {
                self.insert(other);
            } else {
                self.remove(other);
            }
        }
        /// The bitwise and (`&`) of the bits in `self` and `other`.
        #[inline]
        #[must_use]
        pub const fn intersection(self, other: Self) -> Self {
            Self(self.0 & other.0)
        }
        /// The bitwise or (`|`) of the bits in `self` and `other`.
        #[inline]
        #[must_use]
        pub const fn union(self, other: Self) -> Self {
            Self(self.0 | other.0)
        }
        /// The intersection of `self` with the complement of `other` (`&!`).
        ///
        /// This method is not equivalent to `self & !other` when `other` has unknown bits set.
        /// `difference` won't truncate `other`, but the `!` operator will.
        #[inline]
        #[must_use]
        pub const fn difference(self, other: Self) -> Self {
            Self(self.0 & !other.0)
        }
        /// The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
        #[inline]
        #[must_use]
        pub const fn symmetric_difference(self, other: Self) -> Self {
            Self(self.0 ^ other.0)
        }
        /// The bitwise negation (`!`) of the bits in `self`, truncating the result.
        #[inline]
        #[must_use]
        pub const fn complement(self) -> Self {
            Self::from_bits_truncate(!self.0)
        }
    }
    impl ::bitflags::__private::core::fmt::Binary for InternalBitFlags {
        fn fmt(
            &self,
            f: &mut ::bitflags::__private::core::fmt::Formatter,
        ) -> ::bitflags::__private::core::fmt::Result {
            let inner = self.0;
            ::bitflags::__private::core::fmt::Binary::fmt(&inner, f)
        }
    }
    impl ::bitflags::__private::core::fmt::Octal for InternalBitFlags {
        fn fmt(
            &self,
            f: &mut ::bitflags::__private::core::fmt::Formatter,
        ) -> ::bitflags::__private::core::fmt::Result {
            let inner = self.0;
            ::bitflags::__private::core::fmt::Octal::fmt(&inner, f)
        }
    }
    impl ::bitflags::__private::core::fmt::LowerHex for InternalBitFlags {
        fn fmt(
            &self,
            f: &mut ::bitflags::__private::core::fmt::Formatter,
        ) -> ::bitflags::__private::core::fmt::Result {
            let inner = self.0;
            ::bitflags::__private::core::fmt::LowerHex::fmt(&inner, f)
        }
    }
    impl ::bitflags::__private::core::fmt::UpperHex for InternalBitFlags {
        fn fmt(
            &self,
            f: &mut ::bitflags::__private::core::fmt::Formatter,
        ) -> ::bitflags::__private::core::fmt::Result {
            let inner = self.0;
            ::bitflags::__private::core::fmt::UpperHex::fmt(&inner, f)
        }
    }
    impl ::bitflags::__private::core::ops::BitOr for InternalBitFlags {
        type Output = Self;
        /// The bitwise or (`|`) of the bits in `self` and `other`.
        #[inline]
        fn bitor(self, other: InternalBitFlags) -> Self {
            self.union(other)
        }
    }
    impl ::bitflags::__private::core::ops::BitOrAssign for InternalBitFlags {
        /// The bitwise or (`|`) of the bits in `self` and `other`.
        #[inline]
        fn bitor_assign(&mut self, other: Self) {
            self.insert(other);
        }
    }
    impl ::bitflags::__private::core::ops::BitXor for InternalBitFlags {
        type Output = Self;
        /// The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
        #[inline]
        fn bitxor(self, other: Self) -> Self {
            self.symmetric_difference(other)
        }
    }
    impl ::bitflags::__private::core::ops::BitXorAssign for InternalBitFlags {
        /// The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
        #[inline]
        fn bitxor_assign(&mut self, other: Self) {
            self.toggle(other);
        }
    }
    impl ::bitflags::__private::core::ops::BitAnd for InternalBitFlags {
        type Output = Self;
        /// The bitwise and (`&`) of the bits in `self` and `other`.
        #[inline]
        fn bitand(self, other: Self) -> Self {
            self.intersection(other)
        }
    }
    impl ::bitflags::__private::core::ops::BitAndAssign for InternalBitFlags {
        /// The bitwise and (`&`) of the bits in `self` and `other`.
        #[inline]
        fn bitand_assign(&mut self, other: Self) {
            *self = Self::from_bits_retain(self.bits()).intersection(other);
        }
    }
    impl ::bitflags::__private::core::ops::Sub for InternalBitFlags {
        type Output = Self;
        /// The intersection of `self` with the complement of `other` (`&!`).
        ///
        /// This method is not equivalent to `self & !other` when `other` has unknown bits set.
        /// `difference` won't truncate `other`, but the `!` operator will.
        #[inline]
        fn sub(self, other: Self) -> Self {
            self.difference(other)
        }
    }
    impl ::bitflags::__private::core::ops::SubAssign for InternalBitFlags {
        /// The intersection of `self` with the complement of `other` (`&!`).
        ///
        /// This method is not equivalent to `self & !other` when `other` has unknown bits set.
        /// `difference` won't truncate `other`, but the `!` operator will.
        #[inline]
        fn sub_assign(&mut self, other: Self) {
            self.remove(other);
        }
    }
    impl ::bitflags::__private::core::ops::Not for InternalBitFlags {
        type Output = Self;
        /// The bitwise negation (`!`) of the bits in `self`, truncating the result.
        #[inline]
        fn not(self) -> Self {
            self.complement()
        }
    }
    impl ::bitflags::__private::core::iter::Extend<InternalBitFlags>
    for InternalBitFlags {
        /// The bitwise or (`|`) of the bits in each flags value.
        fn extend<T: ::bitflags::__private::core::iter::IntoIterator<Item = Self>>(
            &mut self,
            iterator: T,
        ) {
            for item in iterator {
                self.insert(item)
            }
        }
    }
    impl ::bitflags::__private::core::iter::FromIterator<InternalBitFlags>
    for InternalBitFlags {
        /// The bitwise or (`|`) of the bits in each flags value.
        fn from_iter<T: ::bitflags::__private::core::iter::IntoIterator<Item = Self>>(
            iterator: T,
        ) -> Self {
            use ::bitflags::__private::core::iter::Extend;
            let mut result = Self::empty();
            result.extend(iterator);
            result
        }
    }
    impl InternalBitFlags {
        /// Yield a set of contained flags values.
        ///
        /// Each yielded flags value will correspond to a defined named flag. Any unknown bits
        /// will be yielded together as a final flags value.
        #[inline]
        pub const fn iter(&self) -> ::bitflags::iter::Iter<Flags> {
            ::bitflags::iter::Iter::__private_const_new(
                <Flags as ::bitflags::Flags>::FLAGS,
                Flags::from_bits_retain(self.bits()),
                Flags::from_bits_retain(self.bits()),
            )
        }
        /// Yield a set of contained named flags values.
        ///
        /// This method is like [`iter`](#method.iter), except only yields bits in contained named flags.
        /// Any unknown bits, or bits not corresponding to a contained flag will not be yielded.
        #[inline]
        pub const fn iter_names(&self) -> ::bitflags::iter::IterNames<Flags> {
            ::bitflags::iter::IterNames::__private_const_new(
                <Flags as ::bitflags::Flags>::FLAGS,
                Flags::from_bits_retain(self.bits()),
                Flags::from_bits_retain(self.bits()),
            )
        }
    }
    impl ::bitflags::__private::core::iter::IntoIterator for InternalBitFlags {
        type Item = Flags;
        type IntoIter = ::bitflags::iter::Iter<Flags>;
        fn into_iter(self) -> Self::IntoIter {
            self.iter()
        }
    }
    impl InternalBitFlags {
        /// Returns a mutable reference to the raw value of the flags currently stored.
        #[inline]
        pub fn bits_mut(&mut self) -> &mut u32 {
            &mut self.0
        }
    }
    impl Flags {
        /// Get a flags value with all bits unset.
        #[inline]
        pub const fn empty() -> Self {
            Self(InternalBitFlags::empty())
        }
        /// Get a flags value with all known bits set.
        #[inline]
        pub const fn all() -> Self {
            Self(InternalBitFlags::all())
        }
        /// Get the underlying bits value.
        ///
        /// The returned value is exactly the bits set in this flags value.
        #[inline]
        pub const fn bits(&self) -> u32 {
            self.0.bits()
        }
        /// Convert from a bits value.
        ///
        /// This method will return `None` if any unknown bits are set.
        #[inline]
        pub const fn from_bits(
            bits: u32,
        ) -> ::bitflags::__private::core::option::Option<Self> {
            match InternalBitFlags::from_bits(bits) {
                ::bitflags::__private::core::option::Option::Some(bits) => {
                    ::bitflags::__private::core::option::Option::Some(Self(bits))
                }
                ::bitflags::__private::core::option::Option::None => {
                    ::bitflags::__private::core::option::Option::None
                }
            }
        }
        /// Convert from a bits value, unsetting any unknown bits.
        #[inline]
        pub const fn from_bits_truncate(bits: u32) -> Self {
            Self(InternalBitFlags::from_bits_truncate(bits))
        }
        /// Convert from a bits value exactly.
        #[inline]
        pub const fn from_bits_retain(bits: u32) -> Self {
            Self(InternalBitFlags::from_bits_retain(bits))
        }
        /// Get a flags value with the bits of a flag with the given name set.
        ///
        /// This method will return `None` if `name` is empty or doesn't
        /// correspond to any named flag.
        #[inline]
        pub fn from_name(
            name: &str,
        ) -> ::bitflags::__private::core::option::Option<Self> {
            match InternalBitFlags::from_name(name) {
                ::bitflags::__private::core::option::Option::Some(bits) => {
                    ::bitflags::__private::core::option::Option::Some(Self(bits))
                }
                ::bitflags::__private::core::option::Option::None => {
                    ::bitflags::__private::core::option::Option::None
                }
            }
        }
        /// Whether all bits in `self` are unset.
        #[inline]
        pub const fn is_empty(&self) -> bool {
            self.0.is_empty()
        }
        /// Whether all known bits in this flags value are set.
        #[inline]
        pub const fn is_all(&self) -> bool {
            self.0.is_all()
        }
        /// Whether any set bits in `other` are also set in `self`.
        #[inline]
        pub const fn intersects(&self, other: Self) -> bool {
            self.0.intersects(other.0)
        }
        /// Whether all set bits in `other` are also set in `self`.
        #[inline]
        pub const fn contains(&self, other: Self) -> bool {
            self.0.contains(other.0)
        }
        /// The bitwise or (`|`) of the bits in `self` and `other`.
        #[inline]
        pub fn insert(&mut self, other: Self) {
            self.0.insert(other.0)
        }
        /// The intersection of `self` with the complement of `other` (`&!`).
        ///
        /// This method is not equivalent to `self & !other` when `other` has unknown bits set.
        /// `remove` won't truncate `other`, but the `!` operator will.
        #[inline]
        pub fn remove(&mut self, other: Self) {
            self.0.remove(other.0)
        }
        /// The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
        #[inline]
        pub fn toggle(&mut self, other: Self) {
            self.0.toggle(other.0)
        }
        /// Call `insert` when `value` is `true` or `remove` when `value` is `false`.
        #[inline]
        pub fn set(&mut self, other: Self, value: bool) {
            self.0.set(other.0, value)
        }
        /// The bitwise and (`&`) of the bits in `self` and `other`.
        #[inline]
        #[must_use]
        pub const fn intersection(self, other: Self) -> Self {
            Self(self.0.intersection(other.0))
        }
        /// The bitwise or (`|`) of the bits in `self` and `other`.
        #[inline]
        #[must_use]
        pub const fn union(self, other: Self) -> Self {
            Self(self.0.union(other.0))
        }
        /// The intersection of `self` with the complement of `other` (`&!`).
        ///
        /// This method is not equivalent to `self & !other` when `other` has unknown bits set.
        /// `difference` won't truncate `other`, but the `!` operator will.
        #[inline]
        #[must_use]
        pub const fn difference(self, other: Self) -> Self {
            Self(self.0.difference(other.0))
        }
        /// The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
        #[inline]
        #[must_use]
        pub const fn symmetric_difference(self, other: Self) -> Self {
            Self(self.0.symmetric_difference(other.0))
        }
        /// The bitwise negation (`!`) of the bits in `self`, truncating the result.
        #[inline]
        #[must_use]
        pub const fn complement(self) -> Self {
            Self(self.0.complement())
        }
    }
    impl ::bitflags::__private::core::fmt::Binary for Flags {
        fn fmt(
            &self,
            f: &mut ::bitflags::__private::core::fmt::Formatter,
        ) -> ::bitflags::__private::core::fmt::Result {
            let inner = self.0;
            ::bitflags::__private::core::fmt::Binary::fmt(&inner, f)
        }
    }
    impl ::bitflags::__private::core::fmt::Octal for Flags {
        fn fmt(
            &self,
            f: &mut ::bitflags::__private::core::fmt::Formatter,
        ) -> ::bitflags::__private::core::fmt::Result {
            let inner = self.0;
            ::bitflags::__private::core::fmt::Octal::fmt(&inner, f)
        }
    }
    impl ::bitflags::__private::core::fmt::LowerHex for Flags {
        fn fmt(
            &self,
            f: &mut ::bitflags::__private::core::fmt::Formatter,
        ) -> ::bitflags::__private::core::fmt::Result {
            let inner = self.0;
            ::bitflags::__private::core::fmt::LowerHex::fmt(&inner, f)
        }
    }
    impl ::bitflags::__private::core::fmt::UpperHex for Flags {
        fn fmt(
            &self,
            f: &mut ::bitflags::__private::core::fmt::Formatter,
        ) -> ::bitflags::__private::core::fmt::Result {
            let inner = self.0;
            ::bitflags::__private::core::fmt::UpperHex::fmt(&inner, f)
        }
    }
    impl ::bitflags::__private::core::ops::BitOr for Flags {
        type Output = Self;
        /// The bitwise or (`|`) of the bits in `self` and `other`.
        #[inline]
        fn bitor(self, other: Flags) -> Self {
            self.union(other)
        }
    }
    impl ::bitflags::__private::core::ops::BitOrAssign for Flags {
        /// The bitwise or (`|`) of the bits in `self` and `other`.
        #[inline]
        fn bitor_assign(&mut self, other: Self) {
            self.insert(other);
        }
    }
    impl ::bitflags::__private::core::ops::BitXor for Flags {
        type Output = Self;
        /// The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
        #[inline]
        fn bitxor(self, other: Self) -> Self {
            self.symmetric_difference(other)
        }
    }
    impl ::bitflags::__private::core::ops::BitXorAssign for Flags {
        /// The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
        #[inline]
        fn bitxor_assign(&mut self, other: Self) {
            self.toggle(other);
        }
    }
    impl ::bitflags::__private::core::ops::BitAnd for Flags {
        type Output = Self;
        /// The bitwise and (`&`) of the bits in `self` and `other`.
        #[inline]
        fn bitand(self, other: Self) -> Self {
            self.intersection(other)
        }
    }
    impl ::bitflags::__private::core::ops::BitAndAssign for Flags {
        /// The bitwise and (`&`) of the bits in `self` and `other`.
        #[inline]
        fn bitand_assign(&mut self, other: Self) {
            *self = Self::from_bits_retain(self.bits()).intersection(other);
        }
    }
    impl ::bitflags::__private::core::ops::Sub for Flags {
        type Output = Self;
        /// The intersection of `self` with the complement of `other` (`&!`).
        ///
        /// This method is not equivalent to `self & !other` when `other` has unknown bits set.
        /// `difference` won't truncate `other`, but the `!` operator will.
        #[inline]
        fn sub(self, other: Self) -> Self {
            self.difference(other)
        }
    }
    impl ::bitflags::__private::core::ops::SubAssign for Flags {
        /// The intersection of `self` with the complement of `other` (`&!`).
        ///
        /// This method is not equivalent to `self & !other` when `other` has unknown bits set.
        /// `difference` won't truncate `other`, but the `!` operator will.
        #[inline]
        fn sub_assign(&mut self, other: Self) {
            self.remove(other);
        }
    }
    impl ::bitflags::__private::core::ops::Not for Flags {
        type Output = Self;
        /// The bitwise negation (`!`) of the bits in `self`, truncating the result.
        #[inline]
        fn not(self) -> Self {
            self.complement()
        }
    }
    impl ::bitflags::__private::core::iter::Extend<Flags> for Flags {
        /// The bitwise or (`|`) of the bits in each flags value.
        fn extend<T: ::bitflags::__private::core::iter::IntoIterator<Item = Self>>(
            &mut self,
            iterator: T,
        ) {
            for item in iterator {
                self.insert(item)
            }
        }
    }
    impl ::bitflags::__private::core::iter::FromIterator<Flags> for Flags {
        /// The bitwise or (`|`) of the bits in each flags value.
        fn from_iter<T: ::bitflags::__private::core::iter::IntoIterator<Item = Self>>(
            iterator: T,
        ) -> Self {
            use ::bitflags::__private::core::iter::Extend;
            let mut result = Self::empty();
            result.extend(iterator);
            result
        }
    }
    impl Flags {
        /// Yield a set of contained flags values.
        ///
        /// Each yielded flags value will correspond to a defined named flag. Any unknown bits
        /// will be yielded together as a final flags value.
        #[inline]
        pub const fn iter(&self) -> ::bitflags::iter::Iter<Flags> {
            ::bitflags::iter::Iter::__private_const_new(
                <Flags as ::bitflags::Flags>::FLAGS,
                Flags::from_bits_retain(self.bits()),
                Flags::from_bits_retain(self.bits()),
            )
        }
        /// Yield a set of contained named flags values.
        ///
        /// This method is like [`iter`](#method.iter), except only yields bits in contained named flags.
        /// Any unknown bits, or bits not corresponding to a contained flag will not be yielded.
        #[inline]
        pub const fn iter_names(&self) -> ::bitflags::iter::IterNames<Flags> {
            ::bitflags::iter::IterNames::__private_const_new(
                <Flags as ::bitflags::Flags>::FLAGS,
                Flags::from_bits_retain(self.bits()),
                Flags::from_bits_retain(self.bits()),
            )
        }
    }
    impl ::bitflags::__private::core::iter::IntoIterator for Flags {
        type Item = Flags;
        type IntoIter = ::bitflags::iter::Iter<Flags>;
        fn into_iter(self) -> Self::IntoIter {
            self.iter()
        }
    }
};
fn main() {
    {
        ::std::io::_print(format_args!("hello"));
    };
}

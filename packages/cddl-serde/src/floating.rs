//! Exact floating interpretations and target conversion (´[DESIGN-dec:cddl:float-literal-interpretation]´).
//!
//! Two interpretations can use the same target on loan (´[DESIGN-sig:cddl:exact-float-calls]´).
//!
//! ```no_run
//! use pn_cddl_serde::{BinaryTarget, BinaryValue, ConversionFailure, ExactFloat};
//! fn pair(left: &ExactFloat, right: &ExactFloat, target: &BinaryTarget) {
//!     let _first = left.convert(target);
//!     let _second = right.convert(target);
//! }
//! fn widths(value: &ExactFloat) {
//!     let _: Result<BinaryValue, ConversionFailure> = value.convert(&BinaryTarget::Binary16);
//!     let _: Result<BinaryValue, ConversionFailure> = value.convert(&BinaryTarget::Binary32);
//!     let _: Result<BinaryValue, ConversionFailure> = value.convert(&BinaryTarget::Binary64);
//! }
//! ```
//!
//! An exact interpretation keeps its fields private (´[DESIGN-sig:cddl:exact-float-calls]´).
//!
//! ```no_run
//! use pn_cddl_serde::ExactFloat;
//! fn sign(value: ExactFloat) -> bool {
//!     let exact = value;
//!     exact.is_negative()
//! }
//! ```
//!
//! ```compile_fail,E0451
//! use pn_cddl_serde::{BinaryTarget, BinaryValue, ConversionFailure, ExactFloat};
//! fn sign(value: ExactFloat) -> bool {
//!     let exact = ExactFloat {
//!         negative: value.is_negative(),
//!         base: value.base(),
//!         digits: ("0".into(), "0".into()),
//!     };
//!     exact.is_negative()
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde::ExactFloat;
//! fn inspect(value: &ExactFloat) {
//!     let _field = value;
//! }
//! ```
//!
//! ```compile_fail,E0616
//! use pn_cddl_serde::ExactFloat;
//! fn inspect(value: &ExactFloat) {
//!     let _field = &value.negative;
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde::ExactFloat;
//! fn inspect(value: &ExactFloat) {
//!     let _field = value;
//! }
//! ```
//!
//! ```compile_fail,E0616
//! use pn_cddl_serde::ExactFloat;
//! fn inspect(value: &ExactFloat) {
//!     let _field = &value.base;
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde::ExactFloat;
//! fn inspect(value: &ExactFloat) {
//!     let _field = value;
//! }
//! ```
//!
//! ```compile_fail,E0616
//! use pn_cddl_serde::ExactFloat;
//! fn inspect(value: &ExactFloat) {
//!     let _field = &value.digits;
//! }
//! ```
//!
//! The target widths can grow (´[DESIGN-dec:cbor:exact-floating-target-conversion]´).
//! A consumer leaves room for further widths (´[DESIGN-dec:compatibility:public-further-alternatives]´).
//!
//! ```
//! use pn_cddl_serde::{BinaryTarget, BinaryValue};
//! fn width(value: BinaryTarget) -> u8 {
//!     match value {
//!         BinaryTarget::Binary16 => 16,
//!         BinaryTarget::Binary32 => 32,
//!         BinaryTarget::Binary64 => 64,
//!         _ => 0,
//!     }
//! }
//! ```
//!
//! ```compile_fail,E0004
//! use pn_cddl_serde::{BinaryTarget, BinaryValue};
//! fn width(value: BinaryTarget) -> u8 {
//!     match value {
//!         BinaryTarget::Binary16 => 16,
//!         BinaryTarget::Binary32 => 32,
//!         BinaryTarget::Binary64 => 64,
//!     }
//! }
//! ```
//!
//! `BinaryTarget` offers neither `Copy` nor `Clone` (´[DESIGN-verif:compatibility:public-held-value-contracts]´).
//!
//! ```
//! use pn_cddl_serde::{BinaryTarget, BinaryValue};
//! fn require<T: Clone>() {}
//! require::<&BinaryTarget>();
//! ```
//!
//! ```compile_fail,E0277
//! use pn_cddl_serde::{BinaryTarget, BinaryValue};
//! fn require<T: Clone>() {}
//! require::<BinaryTarget>();
//! ```
//!
//! ```
//! use pn_cddl_serde::{BinaryTarget, BinaryValue};
//! fn require<T: Copy>() {}
//! require::<&BinaryTarget>();
//! ```
//!
//! ```compile_fail,E0277
//! use pn_cddl_serde::{BinaryTarget, BinaryValue};
//! fn require<T: Copy>() {}
//! require::<BinaryTarget>();
//! ```
//!
//! A result can have a further width (´[DESIGN-dec:compatibility:public-further-alternatives]´).
//!
//! ```
//! use pn_cddl_serde::{BinaryTarget, BinaryValue};
//! fn width(value: BinaryValue) -> u8 {
//!     match value {
//!         BinaryValue::Binary16(_) => 16,
//!         BinaryValue::Binary32(_) => 32,
//!         BinaryValue::Binary64(_) => 64,
//!         _ => 0,
//!     }
//! }
//! ```
//!
//! ```compile_fail,E0004
//! use pn_cddl_serde::{BinaryTarget, BinaryValue};
//! fn width(value: BinaryValue) -> u8 {
//!     match value {
//!         BinaryValue::Binary16(_) => 16,
//!         BinaryValue::Binary32(_) => 32,
//!         BinaryValue::Binary64(_) => 64,
//!     }
//! }
//! ```
//!
//! `BinaryValue` offers neither `Copy` nor `Clone` (´[DESIGN-verif:compatibility:public-held-value-contracts]´).
//!
//! ```
//! use pn_cddl_serde::{BinaryTarget, BinaryValue};
//! fn require<T: Clone>() {}
//! require::<&BinaryValue>();
//! ```
//!
//! ```compile_fail,E0277
//! use pn_cddl_serde::{BinaryTarget, BinaryValue};
//! fn require<T: Clone>() {}
//! require::<BinaryValue>();
//! ```
//!
//! ```
//! use pn_cddl_serde::{BinaryTarget, BinaryValue};
//! fn require<T: Copy>() {}
//! require::<&BinaryValue>();
//! ```
//!
//! ```compile_fail,E0277
//! use pn_cddl_serde::{BinaryTarget, BinaryValue};
//! fn require<T: Copy>() {}
//! require::<BinaryValue>();
//! ```
//!

use core::fmt;

/// The base of both the significand and the scale (´[DESIGN-sig:cddl:exact-float-calls]´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Base {
    /// A binary scale.
    Two,
    /// A decimal scale.
    Ten,
}

/// A requested binary floating width (´[DESIGN-sig:cddl:exact-float-calls]´).
#[derive(Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum BinaryTarget {
    /// IEEE 754 binary16.
    Binary16,
    /// IEEE 754 binary32.
    Binary32,
    /// IEEE 754 binary64.
    Binary64,
}

/// An exact finite result at the requested width (´[DESIGN-sig:cddl:exact-float-calls]´).
#[derive(Debug)]
#[non_exhaustive]
pub enum BinaryValue {
    /// Binary16 bits.
    Binary16(u16),
    /// Binary32 bits.
    Binary32(u32),
    /// Binary64 bits.
    Binary64(u64),
}

/// A failure to represent the exact value at the selected target (´[DESIGN-sig:cddl:exact-float-calls]´).
#[derive(Debug, Eq, PartialEq)]
pub enum ConversionFailure {
    /// The magnitude exceeds the largest finite magnitude.
    Overflow(BinaryTarget),
    /// The nonzero magnitude lies below the least positive subnormal.
    Underflow(BinaryTarget),
    /// The value lies in range but requires rounding.
    Inexact(BinaryTarget),
}

impl fmt::Display for ConversionFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::unwritten((self, formatter))
    }
}

impl core::error::Error for ConversionFailure {}

/// A compact exact interpretation with the sign retained even at zero (´[DESIGN-sig:cddl:exact-float-calls]´).
pub struct ExactFloat {
    negative: bool,
    base: Base,
    // Justified: Conversion needs these digits and its body is unwritten.
    #[expect(dead_code, reason = "Conversion has no body yet")]
    digits: (String, String),
}

impl fmt::Debug for ExactFloat {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::unwritten((self, formatter))
    }
}

impl ExactFloat {
    /// Reports whether the literal has a negative sign (´[DESIGN-sig:cddl:exact-float-calls]´).
    #[must_use]
    pub fn is_negative(&self) -> bool {
        self.negative
    }

    /// Gives the base of the exact interpretation (´[DESIGN-sig:cddl:exact-float-calls]´).
    #[must_use]
    pub fn base(&self) -> Base {
        self.base
    }

    /// Converts exactly and preserves the sign of zero (´[DESIGN-sig:cddl:exact-float-calls]´).
    ///
    /// # Errors
    ///
    /// Identifies the requested width and the reason when the value has no exact finite representation.
    pub fn convert(&self, target: &BinaryTarget) -> Result<BinaryValue, ConversionFailure> {
        crate::unwritten((self, target))
    }
}

#[cfg(test)]
mod tests {
    use super::{Base, ExactFloat};

    /// ´test:unit:stored-zero-gives-its-sign-and-base´
    #[test]
    fn stored_zero_gives_its_sign_and_base() {
        for (negative, base) in [(true, Base::Two), (false, Base::Ten)] {
            let value = ExactFloat {
                negative,
                base,
                digits: ("0".into(), "0".into()),
            };
            assert_eq!(value.is_negative(), negative, "Stored zero sign for {base:?}");
            assert_eq!(value.base(), base, "Stored zero base for negative={negative}");
        }
    }
}

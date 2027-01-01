//! Width and failure choices (´[DESIGN-dec:cbor:exact-floating-target-conversion]´).
//! These cases check public data and bounds (´[DESIGN-verif:compatibility:public-alternative-controls]´).

use pn_cddl_serde::{Base, BinaryTarget, BinaryValue, ConversionFailure, ExactFloat};

/// ´test:integration:two-bases-cover-every-scale´
#[test]
fn two_bases_cover_every_scale() {
    fn radix(base: Base) -> u8 {
        match base {
            Base::Two => 2,
            Base::Ten => 10,
        }
    }

    assert_eq!(radix(Base::Two), 2, "Binary scale");
    assert_eq!(radix(Base::Ten), 10, "Decimal scale");
}

/// ´test:integration:failure-retains-the-requested-width´
#[test]
fn failure_retains_the_requested_width() {
    fn error<T: core::error::Error>() {}
    error::<ConversionFailure>();
    for (reason, width, expected) in [
        (
            ConversionFailure::Overflow(BinaryTarget::Binary16),
            BinaryTarget::Binary16,
            "overflow",
        ),
        (
            ConversionFailure::Underflow(BinaryTarget::Binary32),
            BinaryTarget::Binary32,
            "underflow",
        ),
        (
            ConversionFailure::Inexact(BinaryTarget::Binary64),
            BinaryTarget::Binary64,
            "inexact",
        ),
    ] {
        let (actual, target) = match reason {
            ConversionFailure::Overflow(t) => ("overflow", t),
            ConversionFailure::Underflow(t) => ("underflow", t),
            ConversionFailure::Inexact(t) => ("inexact", t),
        };
        assert_eq!(actual, expected, "Conversion reason at {width:?}");
        assert_eq!(target, width, "Target for {expected}");
    }
}

/// ´test:integration:binary-payloads-use-the-declared-unsigned-widths´
#[test]
fn binary_payloads_use_the_declared_unsigned_widths() {
    let _: fn(u16) -> BinaryValue = BinaryValue::Binary16;
    let _: fn(u32) -> BinaryValue = BinaryValue::Binary32;
    let _: fn(u64) -> BinaryValue = BinaryValue::Binary64;
}

/// ´test:integration:exact-interpretation-is-shareable´
#[test]
fn exact_interpretation_is_shareable() {
    fn shared<T: Send + Sync>() {}
    shared::<ExactFloat>();
    shared::<&ExactFloat>();
}

//! Account schedule edition 0 (´[DESIGN-dec:execution:provisional-schedule]´). These cases cover literal selections,
//! storage and derived comparisons (´[DESIGN-dec:operation:root-selection]´)
//! (´[DESIGN-dec:compatibility:public-offered-traits]´)
//! (´[DESIGN-dec:execution:question-dimensions]´)
//! (´[DESIGN-dec:operation:vocabulary-and-provider-home]´)
//! (´[DESIGN-dec:execution:entry-initial-spent]´)
//! (´[DESIGN-def:admission:middleware-continuation]´)
//! (´[DESIGN-sig:adapters:supplier-publication]´).
//! They exercise no scheduled arithmetic or refusal formatting.

use core::cmp::Ordering::{Equal, Greater, Less};
use core::error::Error;
use core::fmt::{Debug, Display};
use pn_operation_account::{
    Allowance, CostFormula, Dimension, HostWorkEntry, InitialSpent, Limit, Natural, Raise, SizeRefusal, SupplierPublication,
};

const fn value<T: Debug + Send + Sync + Clone + Eq>(_: &T) {}

const fn shared<T: Debug + Send + Sync + Clone>(_: &T) {}

const fn reason<T: Error + Display + Send + Sync + Eq>(_: &T) {}

/// Unsigned inputs retain their magnitude across the high bit.
/// ´test:integration:machine-values-keep-unsigned-order´
#[test]
fn machine_values_keep_unsigned_order() {
    let zero = Natural::from(0_u64);
    let one = Natural::from(1_u64);
    let low = Natural::from(0x7fff_ffff_ffff_ffff_u64);
    let high = Natural::from(0x8000_0000_0000_0000_u64);
    let last = Natural::from(u64::MAX);
    value(&last);
    assert_eq!(zero.as_u64(), Some(0));
    assert_eq!(one.as_u64(), Some(1));
    assert_eq!(low.as_u64(), Some(9_223_372_036_854_775_807));
    assert_eq!(high.as_u64(), Some(9_223_372_036_854_775_808));
    assert_eq!(last.as_u64(), Some(18_446_744_073_709_551_615));
    for (left, right, order) in [
        (&zero, &zero, Equal),
        (&zero, &one, Less),
        (&one, &zero, Greater),
        (&low, &high, Less),
        (&high, &low, Greater),
        (&high, &last, Less),
        (&last, &last, Equal),
        (&last, &zero, Greater),
    ] {
        assert_eq!(left.cmp(right), order, "{left:?} versus {right:?}");
        assert_eq!(left.partial_cmp(right), Some(order), "{left:?} versus {right:?}");
        assert_eq!(left == right, order == Equal, "{left:?} versus {right:?}");
    }
}

/// A bounded zero differs from an absent ceiling.
/// ´test:integration:zero-has-a-finite-ceiling´
#[test]
fn zero_has_a_finite_ceiling() {
    let zero = Limit::Bounded(Natural::from(0_u64));
    let one = Limit::Bounded(Natural::from(1_u64));
    value(&zero);
    for (limit, expected) in [(zero.clone(), Some(0)), (one.clone(), Some(1)), (Limit::Unbounded, None)] {
        let amount = match &limit {
            Limit::Bounded(number) => number.as_u64(),
            Limit::Unbounded => None,
        };
        assert_eq!(amount, expected, "{limit:?}");
    }
    assert_eq!(zero, Limit::Bounded(Natural::from(0_u64)));
    assert_ne!(zero, one);
    assert_ne!(zero, Limit::Unbounded);
    assert_eq!(Limit::Unbounded, Limit::Unbounded);
}

/// Swapping the two selections changes the record.
/// ´test:integration:allowances-distinguish-the-two-ceilings´
#[test]
fn allowances_distinguish_the_two_ceilings() {
    let finite = Limit::Bounded(Natural::from(3_u64));
    let mut allowance = Allowance {
        work: finite.clone(),
        invocations: Limit::Unbounded,
    };
    value(&allowance);
    let original = allowance.clone();
    assert_eq!(allowance.work, finite);
    assert_eq!(allowance.invocations, Limit::Unbounded);
    assert_eq!(allowance, original);
    allowance.work = Limit::Unbounded;
    assert_ne!(allowance, original);
    allowance.invocations = finite.clone();
    assert_ne!(allowance, original);
    allowance.work = finite;
    assert_ne!(allowance, original);
}

/// Each addition and starting amount has its own field, including zero.
/// ´test:integration:zero-and-nonzero-amounts-remain-independent´
#[test]
fn zero_and_nonzero_amounts_remain_independent() {
    let zero = Natural::from(0_u64);
    let five = Natural::from(5_u64);
    let mut raise = Raise {
        work: zero.clone(),
        invocations: zero.clone(),
    };
    let mut spent = InitialSpent {
        work: five.clone(),
        invocations: zero.clone(),
    };
    value(&raise);
    value(&spent);
    let additions = raise.clone();
    let initial = spent.clone();
    assert_eq!(raise.work, zero);
    assert_eq!(raise.invocations, zero);
    assert_eq!(spent.work, five);
    assert_eq!(spent.invocations, zero);
    assert_eq!(raise, additions);
    assert_eq!(spent, initial);
    raise.invocations = five.clone();
    spent.work = zero.clone();
    assert_ne!(raise, additions);
    assert_ne!(spent, initial);
    raise.invocations = zero;
    raise.work = five.clone();
    spent.work = five.clone();
    spent.invocations = five;
    assert_ne!(raise, additions);
    assert_ne!(spent, initial);
}

/// The direction remains observable even for a zero operand.
/// ´test:integration:entries-preserve-direction-and-amount´
#[test]
fn entries_preserve_direction_and_amount() {
    use HostWorkEntry::{Deduction, Increase};

    let zero = Natural::from(0_u64);
    let two = Natural::from(2_u64);
    for (entry, expected) in [
        (Deduction(zero.clone()), (false, Some(0))),
        (Increase(zero.clone()), (true, Some(0))),
        (Deduction(two.clone()), (false, Some(2))),
        (Increase(two.clone()), (true, Some(2))),
    ] {
        value(&entry);
        assert_eq!(entry.clone(), entry, "{entry:?}");
        let pair = match &entry {
            Deduction(amount) => (false, amount.as_u64()),
            Increase(amount) => (true, amount.as_u64()),
        };
        assert_eq!(pair, expected, "{entry:?}");
    }
    assert_eq!(Deduction(zero.clone()), Deduction(zero.clone()));
    assert_eq!(Increase(two.clone()), Increase(two.clone()));
    assert_ne!(Deduction(zero.clone()), Increase(zero.clone()));
    assert_ne!(Increase(zero.clone()), Increase(two.clone()));
    assert_ne!(Deduction(two), Deduction(zero));
}

/// A full match distinguishes the two schedule quantities.
/// ´test:integration:dimensions-distinguish-work-from-invocations´
#[test]
fn dimensions_distinguish_work_from_invocations() {
    for (dimension, expected) in [(Dimension::Work, "W"), (Dimension::Invocations, "I")] {
        value(&dimension);
        let copied = dimension;
        let symbol = match copied {
            Dimension::Work => "W",
            Dimension::Invocations => "I",
        };
        assert_eq!(symbol, expected, "{dimension:?}");
        assert_eq!(copied, dimension, "{dimension:?}");
    }
    assert_ne!(Dimension::Work, Dimension::Invocations);
}

/// A plain size refusal has no further cause.
/// ´test:integration:size-refusal-ends-the-cause-chain´
#[test]
fn size_refusal_ends_the_cause_chain() {
    reason(&SizeRefusal);
    assert_eq!(SizeRefusal, SizeRefusal);
    assert!(SizeRefusal.source().is_none());
}

/// Both declarations can be cloned and shared.
/// ´test:integration:publication-and-formula-support-sharing´
#[test]
fn publication_and_formula_support_sharing() {
    let formula = CostFormula::constant(Natural::from(2_u64));
    shared(&formula);
    let publication = SupplierPublication::new("one", "unit", formula);
    shared(&publication);
}

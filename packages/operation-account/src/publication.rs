//! Supplier declarations for the account schedule
//! (´[DESIGN-sig:adapters:supplier-publication]´).
//!
//! A declaration is complete when constructed. Each later statement
//! changes one term or the single result bound.

use core::num::NonZeroU64;

use crate::Natural;

/// The cost identity, supported domain and formula published for an operator
/// (´[DESIGN-sig:adapters:supplier-publication]´).
///
/// The supplier warrants that the formula describes finite computation
/// in this domain. The binding gives the operator its semantic identity.
///
/// ```
/// use pn_operation_account::{CostFormula, Natural, SupplierPublication};
///
/// let work = Natural::from(4_u64);
/// let formula = CostFormula::constant(work);
/// let publication = SupplierPublication::new("scan", "empty", formula);
/// let bounded = publication.result_octets(Natural::from(0_u64));
/// let other = bounded.clone().result_occurrences(Natural::from(1_u64));
/// ```
///
/// A publication requires a formula (´[DESIGN-verif:constraints:descriptor-focused-controls]´)
/// (´[DESIGN-verif:adapters:supplied-support]´).
///
/// ```
/// use pn_operation_account::{CostFormula, Natural, SupplierPublication};
///
/// let formula = CostFormula::constant(Natural::from(4_u64));
/// let _declared = SupplierPublication::new("scan", "empty", formula);
/// ```
///
/// ```compile_fail,E0061
/// use pn_operation_account::{CostFormula, Natural, SupplierPublication};
///
/// let formula = CostFormula::constant(Natural::from(4_u64));
/// let _declared = SupplierPublication::new("scan", "empty");
/// ```
///
/// A publication requires a cost identity (´[DESIGN-verif:constraints:descriptor-focused-controls]´).
///
/// ```
/// use pn_operation_account::{CostFormula, Natural, SupplierPublication};
///
/// let formula = CostFormula::constant(Natural::from(4_u64));
/// let _declared = SupplierPublication::new("scan", "empty", formula);
/// ```
///
/// ```compile_fail,E0061
/// use pn_operation_account::{CostFormula, Natural, SupplierPublication};
///
/// let formula = CostFormula::constant(Natural::from(4_u64));
/// let _declared = SupplierPublication::new("empty", formula);
/// ```
///
/// A bound requires a limit (´[DESIGN-verif:constraints:descriptor-focused-controls]´).
///
/// ```
/// use pn_operation_account::{CostFormula, Natural, SupplierPublication};
///
/// let formula = CostFormula::constant(Natural::from(4_u64));
/// let publication = SupplierPublication::new("scan", "empty", formula);
/// let _declared = publication.result_octets(Natural::from(1_u64));
/// ```
///
/// ```compile_fail,E0061
/// use pn_operation_account::{CostFormula, Natural, SupplierPublication};
///
/// let formula = CostFormula::constant(Natural::from(4_u64));
/// let publication = SupplierPublication::new("scan", "empty", formula);
/// let _declared = publication.result_octets();
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct SupplierPublication {
    // Justified: The storage call is built and its unit test reads this field.
    #[cfg_attr(not(test), expect(dead_code, reason = "Built calls store it and unit tests read it"))]
    cost: &'static str,
    // Justified: The storage call is built and its unit test reads this field.
    #[cfg_attr(not(test), expect(dead_code, reason = "Built calls store it and unit tests read it"))]
    domain: &'static str,
    // Justified: The storage call is built and its unit test reads this field.
    #[cfg_attr(not(test), expect(dead_code, reason = "Built calls store it and unit tests read it"))]
    formula: CostFormula,
    bound: Option<ResultBound>,
}

#[derive(Clone, Debug)]
enum ResultBound {
    Octets {
        // Justified: The storage call is built and its unit test reads this field.
        #[cfg_attr(not(test), expect(dead_code, reason = "Built calls store it and unit tests read it"))]
        limit: Natural,
    },
    Occurrences {
        // Justified: The storage call is built and its unit test reads this field.
        #[cfg_attr(not(test), expect(dead_code, reason = "Built calls store it and unit tests read it"))]
        limit: Natural,
    },
}

impl SupplierPublication {
    /// Publishes all required operands together, with the result initially
    /// free of a declared bound (´[DESIGN-sig:adapters:supplier-publication]´).
    ///
    /// The supplier warrants that a cost identity stands for one formula.
    /// Construction stores the declaration verbatim.
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn new(cost: &'static str, domain: &'static str, formula: CostFormula) -> Self {
        Self {
            cost,
            domain,
            formula,
            bound: None,
        }
    }

    /// Bounds the extent of the result payload in octets
    /// (´[DESIGN-sig:adapters:supplier-publication]´).
    ///
    /// This replaces a prior declaration in either unit. Zero declares
    /// that the result has an empty payload.
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn result_octets(mut self, limit: Natural) -> Self {
        self.bound = Some(ResultBound::Octets { limit });
        self
    }

    /// Bounds the number of occurrences in the result
    /// (´[DESIGN-sig:adapters:supplier-publication]´).
    ///
    /// This replaces a prior declaration in either unit. The number
    /// of occurrences counts independently of the payload extent.
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn result_occurrences(mut self, limit: Natural) -> Self {
        self.bound = Some(ResultBound::Occurrences { limit });
        self
    }
}

/// The fixed work and optional block and occurrence terms of a supplied call
/// (´[DESIGN-sig:adapters:supplier-publication]´)
/// (´[DESIGN-dec:execution:supplied-cost-formula]´).
///
/// The two terms vary independently. A later statement for a term
/// replaces that term in full and keeps the other one.
///
/// ```
/// use core::num::NonZeroU64;
/// use pn_operation_account::{CostFormula, Natural};
///
/// let base = CostFormula::constant(Natural::from(1_u64));
/// let blocks = base.per_block(NonZeroU64::MIN, Natural::from(2_u64));
/// let formula = blocks.per_occurrence(Natural::from(3_u64));
/// let another = formula.clone().per_occurrence(Natural::from(0_u64));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct CostFormula {
    // Justified: The storage call is built and its unit test reads this field.
    #[cfg_attr(not(test), expect(dead_code, reason = "Built calls store it and unit tests read it"))]
    constant: Natural,
    block: Option<(NonZeroU64, Natural)>,
    occurrence: Option<Natural>,
}

impl CostFormula {
    /// Sets the base work for the call
    /// (´[DESIGN-sig:adapters:supplier-publication]´).
    ///
    /// Both variable terms begin absent.
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn constant(work: Natural) -> Self {
        Self {
            constant: work,
            block: None,
            occurrence: None,
        }
    }

    /// States the block size in octets and the work for each started block
    /// (´[DESIGN-sig:adapters:supplier-publication]´).
    ///
    /// The size is positive. Replacing the term replaces both the
    /// size and the work, even if only one operand changed.
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn per_block(mut self, octets: NonZeroU64, work: Natural) -> Self {
        self.block = Some((octets, work));
        self
    }

    /// States the work for each occurrence
    /// (´[DESIGN-sig:adapters:supplier-publication]´).
    ///
    /// A later statement can replace the amount with zero while
    /// keeping the fixed work and any block term.
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn per_occurrence(mut self, work: Natural) -> Self {
        self.occurrence = Some(work);
        self
    }
}

#[cfg(test)]
mod tests {
    //! Publication operands (´[DESIGN-sig:adapters:supplier-publication]´).
    //! These checks cover storage and replacement alone.

    use super::{CostFormula, Natural, NonZeroU64, ResultBound, SupplierPublication};

    /// Each replacement preserves every independent term.
    /// ´test:unit:repeated-statements-replace-only-their-term´
    #[test]
    fn repeated_statements_replace_only_their_term() {
        let base = CostFormula::constant(Natural::from(7_u64));
        assert_eq!(base.constant.as_u64(), Some(7));
        assert!(base.block.is_none());
        assert!(base.occurrence.is_none());

        let first = base
            .per_block(NonZeroU64::MIN, Natural::from(2_u64))
            .per_occurrence(Natural::from(3_u64));
        assert_eq!(first.block, Some((NonZeroU64::MIN, Natural::from(2_u64))));
        assert_eq!(first.occurrence, Some(Natural::from(3_u64)));

        let second = first.clone().per_block(NonZeroU64::MAX, Natural::from(5_u64));
        assert_eq!(first.block, Some((NonZeroU64::MIN, Natural::from(2_u64))));
        assert_eq!(second.occurrence, Some(Natural::from(3_u64)));
        let last = second.per_occurrence(Natural::from(0_u64));
        assert_eq!(last.constant.as_u64(), Some(7));
        assert_eq!(last.block, Some((NonZeroU64::MAX, Natural::from(5_u64))));
        assert_eq!(last.occurrence, Some(Natural::from(0_u64)));
    }

    /// Both methods write the same slot and preserve the original declaration.
    /// ´test:unit:later-bound-replaces-either-unit´
    #[test]
    fn later_bound_replaces_either_unit() {
        let formula = CostFormula::constant(Natural::from(11_u64))
            .per_block(NonZeroU64::MIN, Natural::from(5_u64))
            .per_occurrence(Natural::from(3_u64));
        let base = SupplierPublication::new("visit", "arrays", formula);
        assert!(base.bound.is_none());
        let bytes = base.result_octets(Natural::from(8_u64));
        assert!(
            matches!(&bytes.bound, Some(ResultBound::Octets { limit }) if limit.as_u64() == Some(8)),
            "bytes bound: {:?}",
            bytes.bound
        );
        let copy = bytes.clone();
        assert!(
            matches!(&copy.bound, Some(ResultBound::Octets { limit }) if limit.as_u64() == Some(8)),
            "cloned bound: {:?}",
            copy.bound
        );
        let shorter = bytes.result_octets(Natural::from(4_u64));
        assert!(
            matches!(&shorter.bound, Some(ResultBound::Octets { limit }) if limit.as_u64() == Some(4)),
            "shorter bound: {:?}",
            shorter.bound
        );
        let count = shorter.result_occurrences(Natural::from(2_u64));
        assert!(
            matches!(&count.bound, Some(ResultBound::Occurrences { limit }) if limit.as_u64() == Some(2)),
            "count bound: {:?}",
            count.bound
        );
        let empty = count.result_occurrences(Natural::from(0_u64));
        assert!(
            matches!(&empty.bound, Some(ResultBound::Occurrences { limit }) if limit.as_u64() == Some(0)),
            "empty bound: {:?}",
            empty.bound
        );
        let again = empty.result_octets(Natural::from(1_u64));
        assert!(
            matches!(&again.bound, Some(ResultBound::Octets { limit }) if limit.as_u64() == Some(1)),
            "again bound: {:?}",
            again.bound
        );
        for (case, item) in [("clone", copy), ("replacement", again)] {
            assert_eq!(item.cost, "visit", "{case}");
            assert_eq!(item.domain, "arrays", "{case}");
            assert_eq!(item.formula.constant.as_u64(), Some(11), "{case}");
            assert_eq!(item.formula.block, Some((NonZeroU64::MIN, Natural::from(5_u64))), "{case}");
            assert_eq!(item.formula.occurrence, Some(Natural::from(3_u64)), "{case}");
        }
    }
}

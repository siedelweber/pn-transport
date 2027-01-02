//! Evidence beside a delivered value (´[DESIGN-dec:operation:extraction]´).

use core::fmt;
use core::ops::Deref;

use crate::{CoverageUnit, Ending, SettlementExtract, StopCause, Usage};

/// A delivered value with the evidence of the question that yielded it
/// (´[DESIGN-sig:operation:attempt-part]´).
///
/// The caller can borrow the value for reading
/// (´[DESIGN-sig:operation:attempt-part]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(v: &Established<u8>) -> &u8 { v }
/// ```
///
/// ```compile_fail,E0596
/// use pn_operation_account::*;
/// fn read(v: &mut Established<u8>) -> &mut u8 { v }
/// ```
///
/// The caller cannot require `Clone` of this evidence
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// fn need<T: Clone>() {}
/// need::<Usage>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn need<T: Clone>() {}
/// need::<Established<u8>>();
/// ```
///
/// The caller cannot demand equality of `Established<u8>`
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// fn compare<T: PartialEq>() {}
/// compare::<Ending>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn compare<T: PartialEq>() {}
/// compare::<Established<u8>>();
/// ```
///
/// A host cannot assemble `Established` by a record update
/// (´[DESIGN-sig:operation:attempt-part]´).
///
/// ```
/// use pn_operation_account::*;
/// fn keep(value: Established<u8>) -> Established<u8> { value }
/// ```
///
/// ```compile_fail,E0451
/// use pn_operation_account::*;
/// fn keep(value: Established<u8>) -> Established<u8> { Established { ..value } }
/// ```
pub struct Established<T> {
    value: T,
    observations: Observations,
}

impl<T> Deref for Established<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> Established<T> {
    /// Evidence kept beside the delivered value
    /// (´[DESIGN-sig:operation:attempt-part]´).
    #[must_use]
    // Justified: The signature promises a reading without constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "Only a stored reading is promised")]
    pub fn observations(&self) -> &Observations {
        &self.observations
    }

    /// Take the value and leave its observations behind
    /// (´[DESIGN-sig:operation:attempt-part]´).
    #[must_use]
    pub fn into_inner(self) -> T {
        self.value
    }

    /// Separate the value from its observations
    /// (´[DESIGN-sig:operation:attempt-part]´).
    #[must_use]
    pub fn into_parts(self) -> (T, Observations) {
        (self.value, self.observations)
    }
}

impl<T> fmt::Debug for Established<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::unwritten((self, formatter))
    }
}

/// Evidence kept after taking the value, independent of the owners of duties
/// (´[DESIGN-sig:operation:attempt-part]´).
///
/// The caller cannot require `Clone` of this evidence
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// fn need<T: Clone>() {}
/// need::<Usage>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn need<T: Clone>() {}
/// need::<Observations>();
/// ```
///
/// The caller cannot require `PartialEq` of this evidence
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// fn need<T: PartialEq>() {}
/// need::<Ending>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn need<T: PartialEq>() {}
/// need::<Observations>();
/// ```
///
/// The caller can move the evidence and share a loan of it
/// (´[DESIGN-dec:compatibility:public-thread-promises]´).
///
/// ```
/// use pn_operation_account::*;
/// fn shared<T: Send + Sync>() {}
/// shared::<Observations>();
/// shared::<Established<u64>>();
/// ```
///
/// The fixed evidence stays accessible after extraction
/// (´[DESIGN-sig:operation:attempt-part]´).
///
/// ```
/// use pn_operation_account::*;
/// fn inspect<T>(v: Established<T>) -> (T, Observations) {
///     let o = v.observations();
///     let _: &Ending = o.ending();
///     let _: &Usage = o.usage();
///     let _: &[CoverageUnit] = o.coverage();
///     let _: &SettlementExtract = o.settlement();
///     let _: &[StopCause] = o.secondary_causes();
///     v.into_parts()
/// }
/// fn take<T>(v: Established<T>) -> T { v.into_inner() }
/// ```
///
/// A host cannot assemble `Observations` by a record update
/// (´[DESIGN-sig:operation:attempt-part]´).
///
/// ```
/// use pn_operation_account::*;
/// fn keep(value: Observations) -> Observations { value }
/// ```
///
/// ```compile_fail,E0451
/// use pn_operation_account::*;
/// fn keep(value: Observations) -> Observations { Observations { ..value } }
/// ```
pub struct Observations {
    ending: Ending,
    usage: Usage,
    settlement: SettlementExtract,
    secondary: Vec<StopCause>,
}

impl Observations {
    /// How the question ended
    /// (´[DESIGN-sig:operation:attempt-part]´).
    #[must_use]
    // Justified: The signature promises a reading without constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "Only a stored reading is promised")]
    pub fn ending(&self) -> &Ending {
        &self.ending
    }

    /// The fixed account reading of the completed question
    /// (´[DESIGN-dec:operation:observation-snapshots]´).
    #[must_use]
    // Justified: The signature promises a reading without constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "Only a stored reading is promised")]
    pub fn usage(&self) -> &Usage {
        &self.usage
    }

    /// The units of coverage from the same reading as `usage()`, including work left unjudged
    /// (´[DESIGN-dec:operation:observation-snapshots]´).
    #[must_use]
    pub fn coverage(&self) -> &[CoverageUnit] {
        self.usage.coverage()
    }

    /// Whether no duty was acquired or all acquired duties were settled
    /// (´[DESIGN-sig:operation:attempt-part]´).
    #[must_use]
    // Justified: The signature promises a reading without constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "Only a stored reading is promised")]
    pub fn settlement(&self) -> &SettlementExtract {
        &self.settlement
    }
    /// Secondary causes reached beside the value, in no promised order
    /// (´[DESIGN-dec:operation:extraction]´).
    #[must_use]
    pub fn secondary_causes(&self) -> &[StopCause] {
        &self.secondary
    }
}

impl fmt::Debug for Observations {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::unwritten((self, formatter))
    }
}

#[cfg(test)]
mod tests {
    //! Value and evidence stay paired (´[DESIGN-sig:operation:attempt-part]´).

    use super::*;

    fn saved() -> Established<String> {
        Established {
            value: String::from("first"),
            observations: Observations {
                ending: Ending::Outcome(crate::Outcome::Finished),
                usage: crate::usage::tests::finished_reading(),
                settlement: SettlementExtract::AllSettled,
                secondary: vec![StopCause::SupplierViolation],
            },
        }
    }

    /// Taking the value preserves the other readings when the caller asks for both.
    /// ´test:unit:extraction-keeps-the-value-beside-its-observations´
    #[test]
    fn extraction_keeps_the_value_beside_its_observations() {
        let saved_value = saved();
        assert_eq!(saved_value.as_str(), "first");
        assert_eq!(
            saved_value.observations().ending(),
            &Ending::Outcome(crate::Outcome::Finished)
        );
        let (value, evidence) = saved_value.into_parts();
        assert_eq!(value, "first");
        assert_eq!(evidence.usage().schedule().registration(), Some((6, 2)));
        assert_eq!(evidence.coverage().len(), 1);
        assert!(matches!(evidence.settlement(), SettlementExtract::AllSettled));
        assert_eq!(evidence.secondary_causes(), &[StopCause::SupplierViolation]);
        assert_eq!(saved().into_inner(), "first");
    }
}

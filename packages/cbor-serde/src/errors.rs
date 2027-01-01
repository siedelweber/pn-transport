//! Refusals of native entries and examples of failed form checks (´[DESIGN-sig:cbor:native-entry-errors]´).

use crate::operation::{InvalidDescription, Natural, Occurrence};
use crate::unwritten;

/// The reason a native request left a product unsupplied (´[DESIGN-sig:cbor:native-entry-errors]´).
///
/// A match leaves room for a further case (´[DESIGN-verif:compatibility:public-alternative-controls]´).
///
/// ```
/// use pn_cbor_serde::NativeError;
/// fn inspect(value: &NativeError) -> &'static str {
///     match value {
///         NativeError::Read(..) => "Read",
///         NativeError::Draft(..) => "Draft",
///         NativeError::Form(..) => "Form",
///         NativeError::InvalidDescription(..) => "InvalidDescription",
///         _ => "another cause",
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_cbor_serde::NativeError;
/// fn inspect(value: &NativeError) -> &'static str {
///     match value {
///         NativeError::Read(..) => "Read",
///         NativeError::Draft(..) => "Draft",
///         NativeError::Form(..) => "Form",
///         NativeError::InvalidDescription(..) => "InvalidDescription",
///     }
/// }
/// ```
///
/// A shared reference implements `Copy`. `NativeError` itself offers no `Copy`,
/// so a further alternative can hold data without that trait
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_cbor_serde::NativeError;
/// fn require<T: Copy>() {}
/// require::<&NativeError>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_cbor_serde::NativeError;
/// fn require<T: Copy>() {}
/// require::<NativeError>();
/// ```
///
/// A shared reference implements `Clone`. `NativeError` itself offers no `Clone`,
/// so a further alternative can hold data without that trait
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_cbor_serde::NativeError;
/// fn require<T: Clone>() {}
/// require::<&NativeError>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_cbor_serde::NativeError;
/// fn require<T: Clone>() {}
/// require::<NativeError>();
/// ```
///
/// The whole refusal implements `Error`. Requiring that trait from `ReadError` fails because it is a part (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_cbor_serde::{NativeError, ReadError};
/// fn require<T: core::error::Error>() {}
/// require::<NativeError>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_cbor_serde::{NativeError, ReadError};
/// fn require<T: core::error::Error>() {}
/// require::<ReadError>();
/// ```
#[derive(Debug)]
#[non_exhaustive]
pub enum NativeError {
    /// Malformed input prevented a reading.
    Read(ReadError),
    /// A draft failed certification.
    Draft(DraftError),
    /// The requested encoding could not be produced.
    Form(FormError),
    /// An invalid description prevented every requested result.
    InvalidDescription(InvalidDescription),
}

/// An obligation that failed at the lent draft occurrence (´[DESIGN-sig:cbor:native-entry-errors]´).
///
/// A match leaves room for a further case (´[DESIGN-verif:compatibility:public-alternative-controls]´).
///
/// ```
/// use pn_cbor_serde::DraftObligation;
/// fn inspect(value: &DraftObligation) -> &'static str {
///     match value {
///         DraftObligation::IntegerRange => "IntegerRange",
///         DraftObligation::TagNumberRange => "TagNumberRange",
///         DraftObligation::SimpleCode => "SimpleCode",
///         DraftObligation::Utf8 => "Utf8",
///         DraftObligation::FloatWidth => "FloatWidth",
///         DraftObligation::FloatBits => "FloatBits",
///         _ => "another cause",
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_cbor_serde::DraftObligation;
/// fn inspect(value: &DraftObligation) -> &'static str {
///     match value {
///         DraftObligation::IntegerRange => "IntegerRange",
///         DraftObligation::TagNumberRange => "TagNumberRange",
///         DraftObligation::SimpleCode => "SimpleCode",
///         DraftObligation::Utf8 => "Utf8",
///         DraftObligation::FloatWidth => "FloatWidth",
///         DraftObligation::FloatBits => "FloatBits",
///     }
/// }
/// ```
///
/// A shared reference implements `Copy`. `DraftObligation` itself offers no `Copy`,
/// so a further alternative can hold data without that trait
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_cbor_serde::DraftObligation;
/// fn require<T: Copy>() {}
/// require::<&DraftObligation>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_cbor_serde::DraftObligation;
/// fn require<T: Copy>() {}
/// require::<DraftObligation>();
/// ```
///
/// A shared reference implements `Clone`. `DraftObligation` itself offers no `Clone`,
/// so a further alternative can hold data without that trait
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_cbor_serde::DraftObligation;
/// fn require<T: Clone>() {}
/// require::<&DraftObligation>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_cbor_serde::DraftObligation;
/// fn require<T: Clone>() {}
/// require::<DraftObligation>();
/// ```
#[derive(Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum DraftObligation {
    /// The integer argument is out of range.
    IntegerRange,
    /// The tag number is out of range.
    TagNumberRange,
    /// The supplied simple code is invalid.
    SimpleCode,
    /// The declared text is not UTF-8.
    Utf8,
    /// The supplied float width is unsupported.
    FloatWidth,
    /// The bits do not fill the supported width exactly.
    FloatBits,
}

/// The reason the requested form was not established (´[DESIGN-sig:cbor:native-entry-errors]´).
///
/// A match leaves room for a further case (´[DESIGN-verif:compatibility:public-alternative-controls]´).
///
/// ```
/// use pn_cbor_serde::FormFailure;
/// fn inspect(value: &FormFailure) -> &'static str {
///     match value {
///         FormFailure::Malformed(..) => "Malformed",
///         FormFailure::UnsupportedProfile => "UnsupportedProfile",
///         FormFailure::InvalidSelection => "InvalidSelection",
///         FormFailure::Category => "Category",
///         FormFailure::Requirement(..) => "Requirement",
///         _ => "another cause",
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_cbor_serde::FormFailure;
/// fn inspect(value: &FormFailure) -> &'static str {
///     match value {
///         FormFailure::Malformed(..) => "Malformed",
///         FormFailure::UnsupportedProfile => "UnsupportedProfile",
///         FormFailure::InvalidSelection => "InvalidSelection",
///         FormFailure::Category => "Category",
///         FormFailure::Requirement(..) => "Requirement",
///     }
/// }
/// ```
///
/// A shared reference implements `Copy`. `FormFailure` itself offers no `Copy`,
/// so a further alternative can hold data without that trait
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_cbor_serde::FormFailure;
/// fn require<T: Copy>() {}
/// require::<&FormFailure>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_cbor_serde::FormFailure;
/// fn require<T: Copy>() {}
/// require::<FormFailure>();
/// ```
///
/// A shared reference implements `Clone`. `FormFailure` itself offers no `Clone`,
/// so a further alternative can hold data without that trait
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_cbor_serde::FormFailure;
/// fn require<T: Clone>() {}
/// require::<&FormFailure>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_cbor_serde::FormFailure;
/// fn require<T: Clone>() {}
/// require::<FormFailure>();
/// ```
#[derive(Debug)]
#[non_exhaustive]
pub enum FormFailure {
    /// The octets do not frame one complete item.
    Malformed(ReadError),
    /// The requested profile is unsupported.
    UnsupportedProfile,
    /// The contract supplied an invalid selection.
    InvalidSelection,
    /// The content does not have the selected category.
    Category,
    /// The number of a failed requirement (´[DESIGN-dec:cbor:native-profile-fault]´).
    Requirement(u8),
}

impl core::fmt::Display for NativeError {
    fn fmt(&self, receiver: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        unwritten((self, receiver))
    }
}

impl core::error::Error for NativeError {}

/// The position of a framing fault and what the preceding prefix admits (´[DESIGN-dec:cbor:native-framing-fault]´).
pub struct ReadError {
    // Justified: Giving an owned exact offset still requires a copy.
    #[expect(dead_code, reason = "Giving an owned exact offset still requires a copy")]
    offset: Natural,
    // Justified: The octet membership test awaits its body.
    #[expect(dead_code, reason = "The octet membership test awaits its body")]
    expected: [u64; 4],
    end: bool,
}

impl ReadError {
    /// Gives the zero-based fault position, including the extent for incomplete input
    /// (´[DESIGN-dec:cbor:native-framing-fault]´).
    #[must_use]
    pub fn offset(&self) -> Natural {
        unwritten(self)
    }

    /// Reports whether this octet can extend the prefix before the fault
    /// (´[DESIGN-def:cbor:viable-prefix-expectation]´).
    #[must_use]
    pub fn expects(&self, octet: u8) -> bool {
        unwritten((self, octet))
    }

    /// Reports whether the prefix before the fault can end here
    /// (´[DESIGN-def:cbor:viable-prefix-expectation]´).
    #[must_use]
    pub fn expects_end(&self) -> bool {
        self.end
    }
}

/// The first draft fault in structural order (´[DESIGN-sig:cbor:native-entry-errors]´).
///
/// A caller can keep the original but cannot write its private `obligation` field.
///
/// ```no_run
/// use pn_cbor_serde::*;
/// fn retain(mut old: DraftError, replacement: DraftObligation) -> DraftError {
///     old
/// }
/// ```
///
/// ```compile_fail,E0616
/// use pn_cbor_serde::*;
/// fn retain(mut old: DraftError, replacement: DraftObligation) -> DraftError {
///     old.obligation = replacement;
///     old
/// }
/// ```
///
/// A caller can keep the original but cannot write its private `occurrence` field.
///
/// ```no_run
/// use pn_cbor_serde::*;
/// fn retain(mut old: DraftError, replacement: operation::Occurrence) -> DraftError {
///     old
/// }
/// ```
///
/// ```compile_fail,E0616
/// use pn_cbor_serde::*;
/// fn retain(mut old: DraftError, replacement: operation::Occurrence) -> DraftError {
///     old.occurrence = replacement;
///     old
/// }
/// ```
pub struct DraftError {
    occurrence: Occurrence,
    obligation: DraftObligation,
}

impl DraftError {
    /// Lends the first failing occurrence.
    #[must_use]
    pub fn occurrence(&self) -> &Occurrence {
        &self.occurrence
    }

    /// Lends the obligation at that occurrence.
    #[must_use]
    pub fn obligation(&self) -> &DraftObligation {
        &self.obligation
    }
}

/// A form fault in the request or the content, also used as an example beside a failed check.
/// An unsupported profile concerns the request (´[DESIGN-sig:cbor:native-entry-errors]´).
pub struct FormError {
    failure: FormFailure,
    occurrence: Option<Occurrence>,
    // Justified: Returning an exact received offset would copy it.
    #[expect(dead_code, reason = "Returning an exact received offset would copy it")]
    offset: Option<Natural>,
}

impl FormError {
    /// Lends the cause of the form failure.
    #[must_use]
    pub fn failure(&self) -> &FormFailure {
        &self.failure
    }

    /// Lends the occurrence where one exists. An unsupported profile has none.
    #[must_use]
    pub fn occurrence(&self) -> Option<&Occurrence> {
        self.occurrence.as_ref()
    }

    /// Gives a position only for received bytes
    /// (´[DESIGN-dec:cbor:native-profile-occurrence-witness]´).
    #[must_use]
    pub fn offset(&self) -> Option<Natural> {
        unwritten(self)
    }
}

#[cfg(test)]
mod tests {
    //! Stored coordinates and causes (´[DESIGN-sig:cbor:native-entry-errors]´).
    //! These fixtures check field projection without choosing a fault.

    use super::{DraftError, DraftObligation, FormError, FormFailure, NativeError, ReadError};
    use crate::operation::{Natural, Occurrence, SubjectRoot};

    fn subject() -> Occurrence {
        Occurrence {
            root: SubjectRoot::new(Vec::new(), Some(Natural::from(1_u64))),
            path: Vec::new(),
        }
    }

    /// The expected end distinguishes a complete prefix from an incomplete one.
    /// ´test:unit:read-expectation-returns-both-end-states´
    #[test]
    fn read_expectation_returns_both_end_states() {
        for (case, end) in [("truncated", false), ("trailing", true)] {
            let fault = ReadError {
                offset: Natural::from(1_u64),
                expected: [0; 4],
                end,
            };
            assert_eq!(fault.expects_end(), end, "{case} must retain the expected end flag");
            let refusal = NativeError::Read(fault);
            assert!(
                core::error::Error::source(&refusal).is_none(),
                "{case} has an empty cause chain"
            );
        }
    }

    /// The draft location belongs to the refusal.
    /// ´test:unit:draft-lends-stored-occurrence´
    #[test]
    fn draft_lends_stored_occurrence() {
        let fault = DraftError {
            occurrence: subject(),
            obligation: DraftObligation::IntegerRange,
        };
        assert!(
            std::ptr::eq(fault.occurrence(), &raw const fault.occurrence),
            "draft location must retain identity"
        );
        assert!(
            std::ptr::eq(fault.obligation(), &raw const fault.obligation),
            "draft obligation must retain identity"
        );
    }

    /// A profile request lacks a location and a content failure can have one.
    /// ´test:unit:form-lends-failure-and-optional-occurrence´
    #[test]
    fn form_lends_failure_and_optional_occurrence() {
        let request = FormError {
            failure: FormFailure::UnsupportedProfile,
            occurrence: None,
            offset: None,
        };
        assert!(request.occurrence().is_none(), "unsupported profile has no content location");
        assert!(
            std::ptr::eq(request.failure(), &raw const request.failure),
            "request must lend its own cause"
        );
        let content = FormError {
            failure: FormFailure::Requirement(5),
            occurrence: Some(subject()),
            offset: None,
        };
        assert!(
            matches!((content.occurrence(), &content.occurrence), (Some(held), Some(original)) if std::ptr::eq(held, original)),
            "content must lend its own location"
        );
        assert!(
            std::ptr::eq(content.failure(), &raw const content.failure),
            "content must lend its own cause"
        );
    }

    /// An obligation equals itself and differs from each other declaration.
    /// ´test:unit:draft-obligations-distinguish-each-pair´
    #[test]
    fn draft_obligations_distinguish_each_pair() {
        let alternatives = [
            DraftObligation::IntegerRange,
            DraftObligation::TagNumberRange,
            DraftObligation::SimpleCode,
            DraftObligation::Utf8,
            DraftObligation::FloatWidth,
            DraftObligation::FloatBits,
        ];
        for (left, first) in alternatives.iter().enumerate() {
            for (right, second) in alternatives.iter().enumerate() {
                assert_eq!(first == second, left == right, "obligation pair {left} and {right}");
            }
        }
    }
}

//! What a reader can learn about each obligation
//! (´[DESIGN-dec:operation:coverage-unit-readings]´).

use crate::{CoverageStatus, Judgment, Natural, Occurrence, RootLevel, SettledPlace};

/// An obligation named independently of its outcome
///
/// A reader can write an expectation without asserting that the list
/// has such an entry. Equality compares the facility, list, obligation and
/// optional author name. The texts carry no promise across releases.
/// A list has its own order where specified. The designations themselves
/// have none: the question order places findings.
/// (´[DESIGN-dec:operation:facility-supplied-designations]´).
///
/// ```
/// use pn_operation_account::*;
/// let expected = Obligation::new("syntax", "document", "reading", None);
/// assert_eq!(expected, Obligation::new("syntax", "document", "reading", None));
/// ```
///
/// ```compile_fail,E0369
/// use pn_operation_account::*;
/// let expected = Obligation::new("syntax", "document", "reading", None);
/// let _ = expected < expected;
/// ```
///
/// A caller cannot require `Clone` of this type
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Eq>() {}
/// require::<Obligation>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: Clone>() {}
/// require::<Obligation>();
/// ```
///
/// A caller can read the author's name but cannot read the `facility` text.
/// (´[DESIGN-dec:operation:facility-supplied-designations]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &Obligation) { let _ = &value.name(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &Obligation) { let _ = &value.facility; }
/// ```
///
/// A caller can read the author's name but cannot read the `obligation` text.
/// (´[DESIGN-dec:operation:facility-supplied-designations]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &Obligation) { let _ = &value.name(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &Obligation) { let _ = &value.obligation; }
/// ```
///
/// A caller can read the author's name but cannot read the `list` text.
/// (´[DESIGN-dec:operation:facility-supplied-designations]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &Obligation) { let _ = &value.name(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &Obligation) { let _ = &value.list; }
/// ```
// Justified: The designation uses the same word for the stored text and the constructor operand.
#[expect(clippy::struct_field_names, reason = "The public text calls this part the obligation")]
#[derive(Debug, Eq, PartialEq)]
pub struct Obligation {
    facility: &'static str,
    list: &'static str,
    obligation: &'static str,
    name: Option<&'static str>,
}

impl Obligation {
    /// Stores the designation with the declared name, if any. The list identifies
    /// the expansion published by the facility, even in an entry that embeds it.
    /// (´[DESIGN-dec:operation:facility-supplied-designations]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn new(facility: &'static str, list: &'static str, obligation: &'static str, name: Option<&'static str>) -> Self {
        Self {
            facility,
            list,
            obligation,
            name,
        }
    }

    /// The name the author gave the requirement, where there is one
    /// (´[DESIGN-dec:operation:facility-supplied-designations]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn name(&self) -> Option<&'static str> {
        self.name
    }
}

/// The designation of what a unit stands for
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &CoverageDesignation) {
///     match value {
///         CoverageDesignation::Judgment(_) | CoverageDesignation::Obligation(_) => (),
///     }
/// }
/// ```
#[derive(Debug)]
pub enum CoverageDesignation {
    /// A published judgment, including one selected as a result.
    Judgment(Judgment),
    /// An obligation outside the published lists of judgments.
    Obligation(Obligation),
}

/// The first request for this obligation, or the earliest known in work order
/// when the finding was handed over or the attempt ended
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &CoverageRequest) -> &RequestPlace {
///     match value {
///         CoverageRequest::Settled(place) | CoverageRequest::Unsettled(place) => place,
///     }
/// }
/// ```
#[derive(Debug)]
pub enum CoverageRequest {
    /// No earlier request can replace this one.
    Settled(RequestPlace),
    /// An open or undiscovered request could precede this one.
    Unsettled(RequestPlace),
}

/// Where a request stands, even while its priority is unsettled
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// A caller can read the `place` through its call. The field is private.
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &RequestPlace) { let _ = &value.place(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &RequestPlace) { let _ = &value.place; }
/// ```
///
/// The `selection` call gives the public reading. Its storage is private.
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &RequestPlace) { let _ = &value.selection(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &RequestPlace) { let _ = &value.selection; }
/// ```
///
/// The `origin` call gives the public reading. Its storage is private.
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &RequestPlace) { let _ = &value.origin(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &RequestPlace) { let _ = &value.origin; }
/// ```
#[derive(Debug)]
pub struct RequestPlace {
    place: SettledPlace,
    selection: Option<Natural>,
    origin: Option<RequestOrigin>,
}

/// Where an expanded request originates and its position among the requests of that origin
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// Two origins compare equal when both the occurrence and the position
/// among requests from that occurrence compare equal. Where equality of
/// the roots is left open, that limit also applies to the origins.
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
/// (´[DESIGN-dec:operation:subject-root-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn compare(left: &RequestOrigin, right: &RequestOrigin) -> bool { left == right }
/// fn require<T: Eq>() {}
/// require::<RequestOrigin>();
/// ```
///
/// A caller cannot require `Clone` of an origin
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Clone>() {}
/// require::<CoverageStatus>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: Clone>() {}
/// require::<RequestOrigin>();
/// ```
///
/// A caller cannot require `Copy` of an origin
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Copy>() {}
/// require::<CoverageStatus>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: Copy>() {}
/// require::<RequestOrigin>();
/// ```
///
/// A caller can read the `occurrence` through its call. The field is private.
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &RequestOrigin) { let _ = &value.occurrence(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &RequestOrigin) { let _ = &value.occurrence; }
/// ```
///
/// The `position` call gives the public reading. Its storage is private.
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &RequestOrigin) { let _ = &value.position(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &RequestOrigin) { let _ = &value.position; }
/// ```
#[derive(Debug, Eq, PartialEq)]
pub struct RequestOrigin {
    occurrence: Occurrence,
    position: Natural,
}

/// The occurrence or boundary of an obligation
///
/// An unfamiliar alternative gives neither an occurrence nor an input.
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// Two places compare equal when they have the same alternative and
/// equal coordinates. For an input, both the levels and the optional
/// position reached must agree. Two absent places compare equal.
/// The limits on comparing roots apply both to occurrences and to input places.
/// Where the place of a root is open, equality there remains open too.
/// (´[DESIGN-dec:operation:coverage-unit-readings]´),
/// (´[DESIGN-dec:operation:subject-root-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn compare(left: &CoveragePlace, right: &CoveragePlace) -> bool { left == right }
/// fn require<T: Eq>() {}
/// require::<CoveragePlace>();
/// ```
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &CoveragePlace) {
///     match value {
///         CoveragePlace::Occurrence(_) | CoveragePlace::Input { .. } | CoveragePlace::None => (),
///         _ => (),
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_operation_account::*;
/// fn read(value: &CoveragePlace) {
///     match value {
///         CoveragePlace::Occurrence(_) | CoveragePlace::Input { .. } | CoveragePlace::None => (),
///     }
/// }
/// ```
///
/// A caller cannot require `Clone` of a choice that can grow
/// (´[DESIGN-verif:compatibility:public-held-value-contracts]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Clone>() {}
/// require::<CommonFinding>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: Clone>() {}
/// require::<CoveragePlace>();
/// ```
///
/// A caller cannot require `Copy` of a choice that can grow
/// (´[DESIGN-verif:compatibility:public-held-value-contracts]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Copy>() {}
/// require::<CoverageStatus>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: Copy>() {}
/// require::<CoveragePlace>();
/// ```
#[derive(Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum CoveragePlace {
    /// The assigned or established occurrence.
    Occurrence(Occurrence),
    /// A retained input without an invented occurrence.
    Input {
        /// The input designated by the entry.
        input: Vec<RootLevel>,
        /// The position reached from zero in an enumeration, without its continuation.
        reached: Option<Natural>,
    },
    /// Neither an occurrence nor an input.
    None,
}

/// A direct blocker named by a blocked unit
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// A caller can read the `designation` through its call. The field is private.
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &Blocker) { let _ = &value.designation(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &Blocker) { let _ = &value.designation; }
/// ```
///
/// The `request` call gives the public reading. Its storage is private.
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &Blocker) { let _ = &value.request(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &Blocker) { let _ = &value.request; }
/// ```
///
/// The `place` call gives the public reading. Its storage is private.
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &Blocker) { let _ = &value.place(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &Blocker) { let _ = &value.place; }
/// ```
///
/// The `position` call gives the public reading. Its storage is private.
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &Blocker) { let _ = &value.position(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &Blocker) { let _ = &value.position; }
/// ```
#[derive(Debug)]
pub struct Blocker {
    request: CoverageRequest,
    designation: CoverageDesignation,
    place: CoveragePlace,
    position: Option<Natural>,
}

/// One obligation in the coverage of a check or an entire attempt
///
/// A blocked unit can say that it leaves a part out without identifying
/// that part or giving its location or the number left out.
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// A caller cannot require `Clone` of this type
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Clone>() {}
/// require::<CommonFinding>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: Clone>() {}
/// require::<CoverageUnit>();
/// ```
///
/// A caller cannot require `PartialEq` of this type
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Eq>() {}
/// require::<CoverageStatus>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: PartialEq>() {}
/// require::<CoverageUnit>();
/// ```
///
/// A caller cannot require `PartialOrd` of this type
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Ord>() {}
/// require::<Natural>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: PartialOrd>() {}
/// require::<CoverageUnit>();
/// ```
///
/// A caller can read the `status` through its call. The field is private.
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &CoverageUnit) { let _ = &value.status(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &CoverageUnit) { let _ = &value.status; }
/// ```
///
/// The `request` call gives the public reading. Its storage is private.
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &CoverageUnit) { let _ = &value.request(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &CoverageUnit) { let _ = &value.request; }
/// ```
///
/// The `designation` call gives the public reading. Its storage is private.
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &CoverageUnit) { let _ = &value.designation(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &CoverageUnit) { let _ = &value.designation; }
/// ```
///
/// The `place` call gives the public reading. Its storage is private.
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &CoverageUnit) { let _ = &value.place(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &CoverageUnit) { let _ = &value.place; }
/// ```
///
/// The `position` call gives the public reading. Its storage is private.
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &CoverageUnit) { let _ = &value.position(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &CoverageUnit) { let _ = &value.position; }
/// ```
///
/// The `blockers` call gives the public reading. Its storage is private.
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &CoverageUnit) { let _ = &value.blockers(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &CoverageUnit) { let _ = &value.blockers; }
/// ```
///
/// The `leaves_part_out` call gives the public reading. Its storage is private.
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &CoverageUnit) { let _ = &value.leaves_part_out(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &CoverageUnit) { let _ = &value.leaves_part_out; }
/// ```
#[derive(Debug)]
pub struct CoverageUnit {
    status: CoverageStatus,
    request: CoverageRequest,
    designation: CoverageDesignation,
    place: CoveragePlace,
    position: Option<Natural>,
    blockers: Vec<Blocker>,
    leaves_part_out: bool,
}

impl RequestPlace {
    /// The place of this request, also when the first request is unsettled
    /// (´[DESIGN-dec:operation:coverage-unit-readings]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn place(&self) -> &SettledPlace {
        &self.place
    }

    /// The position of the caller's selection from zero, absent for an entry request
    /// (´[DESIGN-dec:operation:coverage-unit-readings]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn selection(&self) -> Option<&Natural> {
        self.selection.as_ref()
    }

    /// The origin of an expanded request, also for a generated selection
    /// (´[DESIGN-dec:operation:coverage-unit-readings]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn origin(&self) -> Option<&RequestOrigin> {
        self.origin.as_ref()
    }
}

impl RequestOrigin {
    /// The occurrence at which the expanded request originates
    /// (´[DESIGN-dec:operation:coverage-unit-readings]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn occurrence(&self) -> &Occurrence {
        &self.occurrence
    }

    /// The position from zero among requests of that origin
    /// (´[DESIGN-dec:operation:coverage-unit-readings]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn position(&self) -> &Natural {
        &self.position
    }
}

impl Blocker {
    /// The settled or provisional request for this obligation
    /// (´[DESIGN-dec:operation:coverage-unit-readings]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn request(&self) -> &CoverageRequest {
        &self.request
    }

    /// The judgment or obligation that this blocker stands for
    /// (´[DESIGN-dec:operation:coverage-unit-readings]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn designation(&self) -> &CoverageDesignation {
        &self.designation
    }

    /// The occurrence or boundary of the obligation
    /// (´[DESIGN-dec:operation:coverage-unit-readings]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn place(&self) -> &CoveragePlace {
        &self.place
    }

    /// Position among obligations with the same request, designation and place or boundary
    ///
    /// The published expansion determines the group even if work stopped early.
    /// A single obligation has no position. The first of several has position zero.
    /// (´[DESIGN-dec:operation:coverage-unit-readings]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn position(&self) -> Option<&Natural> {
        self.position.as_ref()
    }
}

impl CoverageUnit {
    /// The status visible in this coverage
    /// (´[DESIGN-dec:operation:coverage-unit-readings]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn status(&self) -> CoverageStatus {
        self.status
    }

    /// The settled or provisional request for this obligation
    /// (´[DESIGN-dec:operation:coverage-unit-readings]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn request(&self) -> &CoverageRequest {
        &self.request
    }

    /// The judgment or obligation that this unit stands for
    /// (´[DESIGN-dec:operation:coverage-unit-readings]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn designation(&self) -> &CoverageDesignation {
        &self.designation
    }

    /// The occurrence or boundary of the obligation
    /// (´[DESIGN-dec:operation:coverage-unit-readings]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn place(&self) -> &CoveragePlace {
        &self.place
    }

    /// Position among obligations with the same request, designation and place or boundary
    ///
    /// The published expansion determines the group even if work stopped early.
    /// A single obligation has no position. The first of several has position zero.
    /// (´[DESIGN-dec:operation:coverage-unit-readings]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn position(&self) -> Option<&Natural> {
        self.position.as_ref()
    }

    /// The direct blockers in question order, empty unless blocked
    /// (´[DESIGN-dec:operation:coverage-unit-readings]´).
    #[must_use]
    pub fn blockers(&self) -> &[Blocker] {
        &self.blockers
    }

    /// Whether a failed part is withheld from the blockers
    /// (´[DESIGN-dec:operation:coverage-unit-readings]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn leaves_part_out(&self) -> bool {
        self.leaves_part_out
    }
}

#[cfg(test)]
pub mod tests {
    //! The stored coordinates and the visible part of a dependency
    //! (´[DESIGN-dec:operation:coverage-unit-readings]´)
    //! (´[DESIGN-dec:operation:facility-supplied-designations]´).

    use super::*;
    use crate::{PathStep, SubjectRoot};

    /// The designation retains the facility, expansion, obligation and declared name.
    /// ´test:unit:obligation-stores-independent-texts´
    #[test]
    fn obligation_stores_independent_texts() {
        let value = Obligation::new("syntax", "document", "binding", Some("symbol"));
        assert_eq!(value.facility, "syntax");
        assert_eq!(value.list, "document");
        assert_eq!(value.obligation, "binding");
        assert_eq!(value.name(), Some("symbol"));
    }

    /// The origin survives without a caller selection.
    /// ´test:unit:generated-request-lends-origin-without-selection´
    #[test]
    fn generated_request_lends_origin_without_selection() {
        let request = RequestPlace {
            place: SettledPlace::Root,
            selection: None,
            origin: Some(RequestOrigin {
                occurrence: Occurrence {
                    root: SubjectRoot::new(Vec::new(), None),
                    path: vec![PathStep::MapValue],
                },
                position: Natural::from(4_u64),
            }),
        };
        assert!(matches!(request.place(), SettledPlace::Root));
        assert!(request.selection().is_none());
        assert_eq!(
            request.origin().map(|origin| origin.occurrence().path.as_slice()),
            Some([PathStep::MapValue].as_slice())
        );
        assert_eq!(request.origin().and_then(|origin| origin.position().as_u64()), Some(4));
    }

    /// A stored check with an empty list of blockers (´[DESIGN-dec:operation:coverage-unit-readings]´).
    #[must_use]
    pub fn completed_unit() -> CoverageUnit {
        CoverageUnit {
            status: CoverageStatus::Completed,
            request: CoverageRequest::Settled(RequestPlace {
                place: SettledPlace::Root,
                selection: Some(Natural::from(0_u64)),
                origin: None,
            }),
            designation: CoverageDesignation::Judgment(Judgment::Proposition("syntax")),
            place: CoveragePlace::None,
            position: Some(Natural::from(4_u64)),
            blockers: Vec::new(),
            leaves_part_out: false,
        }
    }

    /// The completed unit lends its stored position, empty blockers and clear omission flag.
    /// ´test:unit:completed-unit-lends-empty-blockers´
    #[test]
    fn completed_unit_lends_empty_blockers() {
        let unit = completed_unit();
        assert_eq!(unit.status(), CoverageStatus::Completed);
        assert!(unit.blockers().is_empty());
        assert!(!unit.leaves_part_out());
        assert_eq!(unit.position().and_then(Natural::as_u64), Some(4));
    }

    /// The visible blocker and an omitted part can coexist.
    /// ´test:unit:visible-obligation-and-omission-stand-together´
    #[test]
    fn visible_obligation_and_omission_stand_together() {
        let unit = CoverageUnit {
            status: CoverageStatus::DependencyBlocked,
            request: CoverageRequest::Unsettled(RequestPlace {
                place: SettledPlace::Root,
                selection: Some(Natural::from(2_u64)),
                origin: None,
            }),
            designation: CoverageDesignation::Judgment(Judgment::Proposition("validity")),
            place: CoveragePlace::None,
            position: None,
            blockers: vec![Blocker {
                request: CoverageRequest::Settled(RequestPlace {
                    place: SettledPlace::Root,
                    selection: None,
                    origin: None,
                }),
                designation: CoverageDesignation::Obligation(Obligation::new("reply", "answer", "classification", None)),
                place: CoveragePlace::Input {
                    input: vec![RootLevel::new(Natural::from(1_u64), None, Vec::new())],
                    reached: Some(Natural::from(3_u64)),
                },
                position: Some(Natural::from(0_u64)),
            }],
            leaves_part_out: true,
        };
        assert_eq!(unit.status(), CoverageStatus::DependencyBlocked);
        assert!(matches!(unit.request(), CoverageRequest::Unsettled(p) if p.selection().and_then(Natural::as_u64) == Some(2)));
        assert!(matches!(
            unit.designation(),
            CoverageDesignation::Judgment(Judgment::Proposition("validity"))
        ));
        assert!(matches!(unit.place(), CoveragePlace::None));
        assert!(unit.position().is_none());
        assert!(unit.leaves_part_out());
        assert_eq!(unit.blockers().len(), 1);
        for blocker in unit.blockers() {
            assert!(matches!(blocker.request(), CoverageRequest::Settled(p) if p.origin().is_none()));
            assert!(
                matches!(blocker.designation(), CoverageDesignation::Obligation(o) if o == &Obligation::new("reply", "answer", "classification", None))
            );
            assert!(matches!(blocker.place(), CoveragePlace::Input { input, reached: Some(n) }
                if input.len() == 1 && n.as_u64() == Some(3)));
            assert_eq!(blocker.position().and_then(Natural::as_u64), Some(0));
        }
    }
}

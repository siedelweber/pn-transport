//! Coordinates for comparing expectations with findings
//! (´[DESIGN-dec:operation:subject-root-readings]´).

use crate::Natural;

/// A complete subject root and a finite path within it
/// (´[DESIGN-def:operation:occurrence-coordinates]´).
///
/// A consumer cannot require `PartialOrd` here
/// (´[DESIGN-dec:operation:subject-root-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: core::cmp::Ord>() {}
/// require::<Vec<PathStep>>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: core::cmp::PartialOrd>() {}
/// require::<Occurrence>();
/// ```
#[derive(Debug, Eq, PartialEq)]
pub struct Occurrence {
    /// Origin among the inputs.
    pub root: SubjectRoot,
    /// Steps from the root, empty at the root itself.
    pub path: Vec<PathStep>,
}

/// One input in the chain of descriptions that leads to a subject
/// (´[DESIGN-dec:operation:subject-root-readings]´).
///
/// A caller reads the positions through the level and cannot access its fields directly.
///
/// ```
/// use pn_operation_account::RootLevel;
/// fn read(level: &RootLevel) { let _ = level.role(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::RootLevel;
/// fn read(level: &RootLevel) { let _ = &level.role; }
/// ```
///
/// ```
/// use pn_operation_account::RootLevel;
/// fn read(level: &RootLevel) { let _ = level.input(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::RootLevel;
/// fn read(level: &RootLevel) { let _ = &level.input; }
/// ```
///
/// ```
/// use pn_operation_account::RootLevel;
/// fn read(level: &RootLevel) { let _ = level.members(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::RootLevel;
/// fn read(level: &RootLevel) { let _ = &level.members; }
/// ```
#[derive(Debug, Eq, PartialEq)]
pub struct RootLevel {
    role: Natural,
    input: Option<Natural>,
    members: Vec<Natural>,
}

impl RootLevel {
    /// Stores the zero-based role, input position and successive member positions.
    /// A role admitting several inputs includes position zero even for a single supplied input.
    /// Member counts continue across batches. The complete restored original has no member position.
    /// (´[DESIGN-dec:operation:subject-root-readings]´)
    /// (´[DESIGN-def:operation:occurrence-coordinates]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn new(role: Natural, input: Option<Natural>, members: Vec<Natural>) -> Self {
        Self { role, input, members }
    }

    /// The zero-based position of this role in its own declared list.
    /// It keeps that position when an embedding takes only some roles.
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn role(&self) -> &Natural {
        &self.role
    }

    /// The position among inputs where this role admits several.
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn input(&self) -> Option<&Natural> {
        self.input.as_ref()
    }

    /// The member positions from outermost to innermost.
    #[must_use]
    pub fn members(&self) -> &[Natural] {
        &self.members
    }
}

/// The positions of a subject within the declared inputs
/// (´[DESIGN-dec:operation:subject-root-readings]´).
///
/// A consumer cannot require `PartialOrd` here
/// (´[DESIGN-dec:operation:subject-root-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: core::cmp::Ord>() {}
/// require::<Vec<PathStep>>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: core::cmp::PartialOrd>() {}
/// require::<SubjectRoot>();
/// ```
///
/// A caller can use `levels()` but cannot read the private `levels` field directly
/// (´[DESIGN-dec:operation:subject-root-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn check(mut root: SubjectRoot) { let _ = root.levels(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn check(mut root: SubjectRoot) { let _ = &root.levels; }
/// ```
///
/// A caller can replace a root but cannot assign its levels directly
/// (´[DESIGN-dec:operation:subject-root-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn check(mut root: SubjectRoot) { root = SubjectRoot::new(vec![], None); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn check(mut root: SubjectRoot) { root.levels = vec![]; }
/// ```
///
/// A caller can use `root_role()` but cannot read the private `root_role` field directly.
///
/// ```
/// use pn_operation_account::*;
/// fn read(root: &SubjectRoot) { let _ = root.root_role(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(root: &SubjectRoot) { let _ = &root.root_role; }
/// ```
///
/// The final position cannot be assigned directly.
///
/// ```
/// use pn_operation_account::*;
/// fn write(root: &mut SubjectRoot) { *root = SubjectRoot::new(vec![], None); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn write(root: &mut SubjectRoot) { root.root_role = None; }
/// ```
#[derive(Debug, Eq, PartialEq)]
pub struct SubjectRoot {
    levels: Vec<RootLevel>,
    root_role: Option<Natural>,
}

impl SubjectRoot {
    /// Stores an expectation without checking whether it names a subject.
    /// An embedded description starts another level. Where several roots are declared,
    /// each root stores its own single position after the last level, including zero
    /// for the first root. The declaration fixes that position even when other roots are absent.
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn new(levels: Vec<RootLevel>, root_role: Option<Natural>) -> Self {
        Self { levels, root_role }
    }

    /// The declared levels in embedding order.
    #[must_use]
    pub fn levels(&self) -> &[RootLevel] {
        &self.levels
    }

    /// The position among the roots declared at the final input or member.
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn root_role(&self) -> Option<&Natural> {
        self.root_role.as_ref()
    }
}

/// A path step ordered by alternative and then by its operands
///
/// Compare paths lexicographically with a proper prefix first. Indices
/// and range bounds start at zero. A model role uses its position in
/// the selected edition. Writing a step alone establishes no descendant
/// (´[DESIGN-def:operation:occurrence-coordinates]´).
/// (´[DESIGN-tab:operation:occurrence-path-alternatives]´).
///
/// An external match needs a fallback. Even with an unfamiliar step,
/// the reader can compare paths (´[DESIGN-def:operation:occurrence-coordinates]´)
/// (´[DESIGN-verif:compatibility:public-alternative-controls]´).
///
/// ```
/// use pn_operation_account::*;
/// fn inspect(value: PathStep) {
///     use PathStep::*;
///     match value {
///         ArrayItem(..) | MapEntry(..) | MapKey | MapValue | TagContent | EmbeddedItem | ModelField(..) | ModelItem(..) | ModelVariant(..) | ByteRange(..) => (),
///         _ => (),
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_operation_account::*;
/// fn inspect(value: PathStep) {
///     use PathStep::*;
///     match value {
///         ArrayItem(..) | MapEntry(..) | MapKey | MapValue | TagContent | EmbeddedItem | ModelField(..) | ModelItem(..) | ModelVariant(..) | ByteRange(..) => (),
///     }
/// }
/// ```
///
/// The growing vocabulary withholds Copy
/// (´[DESIGN-verif:compatibility:public-held-value-contracts]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Copy>() {}
/// require::<Disposition>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: Copy>() {}
/// require::<PathStep>();
/// ```
///
/// The growing vocabulary withholds Clone
/// (´[DESIGN-verif:compatibility:public-held-value-contracts]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Clone>() {}
/// require::<Disposition>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: Clone>() {}
/// require::<PathStep>();
/// ```
#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub enum PathStep {
    /// Array index.
    ArrayItem(Natural),
    /// Entry index in retained order.
    MapEntry(Natural),
    /// Key of the selected entry.
    MapKey,
    /// Value of the selected entry.
    MapValue,
    /// Content of a tag.
    TagContent,
    /// Item inside a checked encoding boundary.
    EmbeddedItem,
    /// Field by edition role position.
    ModelField(Natural),
    /// Item by model index.
    ModelItem(Natural),
    /// Variant by edition role position.
    ModelVariant(Natural),
    /// Half-open octet interval within the selected sequence.
    ByteRange(Natural, Natural),
}

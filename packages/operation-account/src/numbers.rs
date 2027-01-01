//! Account quantities and the two independent selections
//! (´[DESIGN-dec:execution:question-dimensions]´).
//!
//! A host can state zero in either dimension. A bounded zero still names
//! a finite ceiling. An unbounded selection has no ceiling.

use core::fmt;

/// An exact finite nonnegative integer for work, counts and extents
/// (´[DESIGN-dec:operation:vocabulary-and-provider-home]´)
/// (´[DESIGN-def:admission:middleware-continuation]´).
///
/// The machine interface uses the same unsigned width on every host.
/// Comparison follows magnitude, including at the largest machine input.
///
/// ```
/// use pn_operation_account::Natural;
///
/// let small = Natural::from(1_u64);
/// let large = Natural::from(u64::MAX);
/// assert!(small < large);
/// assert_eq!(large.as_u64(), Some(u64::MAX));
/// ```
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Natural(u64);

impl From<u64> for Natural {
    fn from(value: u64) -> Self {
        Self(value)
    }
}

impl Natural {
    /// Reads the exact quantity where it fits in an unsigned 64-bit number
    /// (´[DESIGN-dec:operation:vocabulary-and-provider-home]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn as_u64(&self) -> Option<u64> {
        Some(self.0)
    }
}

/// A ceiling for one dimension of the account
/// (´[DESIGN-dec:operation:root-selection]´).
///
/// Zero is a finite selection. The two alternatives cover every selection
/// and a match can name both in full.
///
/// ```
/// use pn_operation_account::{Limit, Natural};
///
/// let zero = Natural::from(0_u64);
/// let limit = Limit::Bounded(zero.clone());
/// let selected = match limit {
///     Limit::Bounded(value) => Some(value),
///     Limit::Unbounded => None,
/// };
/// assert_eq!(selected, Some(zero));
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Limit {
    /// Permit at most the given amount.
    Bounded(Natural),
    /// Leave this dimension without a ceiling.
    Unbounded,
}

/// The independent permissions for one root question
/// (´[DESIGN-dec:operation:root-selection]´)
/// (´[DESIGN-dec:execution:question-dimensions]´).
///
/// Each dimension has its own ceiling. A finite invocation allowance
/// applies even where the host puts no ceiling on work.
///
/// ```
/// use pn_operation_account::{Allowance, Limit, Natural};
///
/// let allowance = Allowance {
///     work: Limit::Unbounded,
///     invocations: Limit::Bounded(Natural::from(2_u64)),
/// };
/// assert_eq!(allowance.work, Limit::Unbounded);
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Allowance {
    /// Permission for cumulative scheduled work.
    pub work: Limit,
    /// Permission for cumulative entries into supplied code.
    pub invocations: Limit,
}

/// Independent additions to the refused selections on a continuation
/// (´[DESIGN-dec:operation:root-selection]´).
///
/// Either addition can be zero, including both together. An unbounded
/// selection stays unbounded. The addition to a bounded selection is finite.
///
/// ```
/// use pn_operation_account::{Natural, Raise};
///
/// let raise = Raise {
///     work: Natural::from(8_u64),
///     invocations: Natural::from(0_u64),
/// };
/// assert_eq!(raise.work.as_u64(), Some(8));
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Raise {
    /// Additional work permitted on the account.
    pub work: Natural,
    /// Additional invocations permitted on the account.
    pub invocations: Natural,
}

/// The amounts declared as spent when a root begins
/// (´[DESIGN-dec:operation:vocabulary-and-provider-home]´)
/// (´[DESIGN-dec:execution:entry-initial-spent]´).
///
/// A continuation preserves this initial selection. Each amount counts as spent
/// alongside later charges. It certifies no earlier work and grants no permission.
///
/// ```
/// use pn_operation_account::{InitialSpent, Natural};
///
/// let spent = InitialSpent {
///     work: Natural::from(13_u64),
///     invocations: Natural::from(1_u64),
/// };
/// assert_eq!(spent.invocations.as_u64(), Some(1));
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InitialSpent {
    /// Work declared as spent at the start.
    pub work: Natural,
    /// Invocations declared as spent at the start.
    pub invocations: Natural,
}

/// A host adjustment to the allowance for one schedule quantity
/// (´[DESIGN-def:admission:middleware-continuation]´)
/// (´[DESIGN-dec:operation:vocabulary-and-provider-home]´).
///
/// The entry certifies no work and contributes nothing to scheduled
/// usage. The host chooses one direction for the whole amount. Zero changes
/// nothing in either direction. A reader can match both cases in full.
///
/// ```
/// use pn_operation_account::{HostWorkEntry, Natural};
///
/// let entry = HostWorkEntry::Deduction(Natural::from(3_u64));
/// let amount = match entry {
///     HostWorkEntry::Deduction(value) => Some(value),
///     HostWorkEntry::Increase(_) => None,
/// };
/// assert_eq!(amount, Some(Natural::from(3_u64)));
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HostWorkEntry {
    /// Reduce the allowance by this amount.
    Deduction(Natural),
    /// Increase the allowance by this amount.
    Increase(Natural),
}

/// Which of the two quantities an account observation concerns
/// (´[DESIGN-dec:execution:question-dimensions]´).
///
/// The schedule counts exactly these quantities. A reader can match
/// them without a default.
///
/// ```
/// use pn_operation_account::{Allowance, Dimension, Limit, Natural};
///
/// let allowance = Allowance {
///     work: Limit::Bounded(Natural::from(5_u64)),
///     invocations: Limit::Unbounded,
/// };
/// let dimension = Dimension::Invocations;
/// let ceiling = match dimension {
///     Dimension::Work => allowance.work,
///     Dimension::Invocations => allowance.invocations,
/// };
/// assert_eq!(ceiling, Limit::Unbounded);
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Dimension {
    /// Cumulative scheduled work.
    Work,
    /// Cumulative calls into consumer code.
    Invocations,
}

/// The host interface cannot express the requested allocation size
/// (´[DESIGN-sig:cbor:native-view-calls]´)
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use core::error::Error;
/// use pn_operation_account::SizeRefusal;
///
/// let refusal = SizeRefusal;
/// assert!(refusal.source().is_none());
/// ```
#[derive(Debug, Eq, PartialEq)]
pub struct SizeRefusal;

impl fmt::Display for SizeRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        unwritten((self, formatter))
    }
}

impl core::error::Error for SizeRefusal {}

// Justified: Only signatures awaiting their bodies call this function.
#[expect(clippy::unimplemented, reason = "Formatting awaits its body")]
fn unwritten<T>(_operands: T) -> ! {
    unimplemented!()
}

//! The visible extent of the order of findings (´[DESIGN-dec:operation:question-order-place]´).

use core::cmp::Ordering;
use core::fmt;

use crate::unwritten;

/// The place of an event within a subscription, retained without a loan
///
/// A continuation retains the request identity. Two places of the same
/// request compare by logical source position. Across requests they are
/// unequal and unordered. A copy retains no evidence or additional rights.
/// Debugging withholds both identity and position.
/// (´[DESIGN-def:operation:subscription-event-place]´).
///
/// A consumer cannot require Hash here
/// (´[DESIGN-def:operation:subscription-event-place]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: core::cmp::PartialOrd>() {}
/// require::<EventPlace>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: core::hash::Hash>() {}
/// require::<EventPlace>();
/// ```
///
/// A consumer cannot require Ord here
/// (´[DESIGN-def:operation:subscription-event-place]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: core::cmp::PartialOrd>() {}
/// require::<EventPlace>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: core::cmp::Ord>() {}
/// require::<EventPlace>();
/// ```
///
/// A caller can compare places but cannot read the private `request` field.
///
/// ```
/// use pn_operation_account::*;
/// fn compare(a: EventPlace, b: EventPlace) -> bool { a == b }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(place: EventPlace) -> u64 { place.request }
/// ```
///
/// A caller can compare places but cannot read the private `position` field.
///
/// ```
/// use pn_operation_account::*;
/// fn compare(a: EventPlace, b: EventPlace) -> bool { a == b }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(place: EventPlace) -> u64 { place.position }
/// ```
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct EventPlace {
    request: u64,
    position: u64,
}

impl PartialOrd for EventPlace {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        unwritten((self, other))
    }
}

impl fmt::Debug for EventPlace {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        unwritten((self, formatter))
    }
}

/// A coordinate on a receiving session item
///
/// Two such places can belong to different items. Neither reveals which item it marks
/// (´[DESIGN-dec:operation:question-order-place]´).
///
/// A consumer cannot require `PartialEq` here
/// (´[DESIGN-dec:operation:question-order-place]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: core::cmp::Eq>() {}
/// require::<Disposition>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: core::cmp::PartialEq>() {}
/// require::<ItemPlace>();
/// ```
///
/// A consumer cannot require `PartialOrd` here
/// (´[DESIGN-dec:operation:question-order-place]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: core::cmp::Ord>() {}
/// require::<PathStep>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: core::cmp::PartialOrd>() {}
/// require::<ItemPlace>();
/// ```
///
/// The item coordinate offers no `Clone`.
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
/// require::<ItemPlace>();
/// ```
///
/// The item coordinate offers no `Copy`.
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
/// require::<ItemPlace>();
/// ```
pub struct ItemPlace {
    _private: (),
}

impl fmt::Debug for ItemPlace {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        unwritten((self, formatter))
    }
}

/// The leading coordinate of a finding in settled order or the place of a coverage request
/// (´[DESIGN-dec:operation:question-order-place]´)
/// (´[DESIGN-dec:operation:coverage-unit-readings]´).
///
/// A request can still be unsettled at this place. The fallback puts it
/// outside the known cases of root, event and item. An external match needs a fallback
/// (´[DESIGN-verif:compatibility:public-alternative-controls]´).
///
/// ```
/// use pn_operation_account::*;
/// fn inspect(value: SettledPlace) {
///     use SettledPlace::*;
///     match value {
///         Root | Event(_) | Item(_) => (),
///         _ => (),
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_operation_account::*;
/// fn inspect(value: SettledPlace) {
///     use SettledPlace::*;
///     match value {
///         Root | Event(_) | Item(_) => (),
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
/// require::<SettledPlace>();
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
/// require::<SettledPlace>();
/// ```
///
/// A consumer cannot require `PartialEq` here
/// (´[DESIGN-dec:operation:question-order-place]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: core::cmp::Eq>() {}
/// require::<Disposition>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: core::cmp::PartialEq>() {}
/// require::<SettledPlace>();
/// ```
///
/// A consumer cannot require `PartialOrd` here
/// (´[DESIGN-dec:operation:question-order-place]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: core::cmp::Ord>() {}
/// require::<PathStep>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: core::cmp::PartialOrd>() {}
/// require::<SettledPlace>();
/// ```
#[derive(Debug)]
#[non_exhaustive]
pub enum SettledPlace {
    /// Neither a subscription event nor a receiving session item.
    Root,
    /// The logical place lent with a subscription event.
    Event(EventPlace),
    /// An item of a receiving session.
    Item(ItemPlace),
}

/// Whether a finding already has its place in question order
/// (´[DESIGN-dec:operation:question-order-place]´).
///
/// Matching the outer choice needs no default. Looking inside the
/// coordinate requires one (´[DESIGN-verif:compatibility:public-alternative-controls]´).
///
/// ```
/// use pn_operation_account::{QuestionOrder, SettledPlace};
/// fn inspect(order: QuestionOrder) {
///     match order {
///         QuestionOrder::Unsettled => (),
///         QuestionOrder::Settled(place) => match place {
///             SettledPlace::Root | SettledPlace::Event(_) | SettledPlace::Item(_) => (),
///             _ => (),
///         },
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_operation_account::{QuestionOrder, SettledPlace};
/// fn inspect(order: QuestionOrder) {
///     match order {
///         QuestionOrder::Unsettled => (),
///         QuestionOrder::Settled(place) => match place {
///             SettledPlace::Root | SettledPlace::Event(_) | SettledPlace::Item(_) => (),
///         },
///     }
/// }
/// ```
///
/// A consumer cannot require `PartialEq` here
/// (´[DESIGN-dec:operation:question-order-place]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: core::cmp::Eq>() {}
/// require::<Disposition>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: core::cmp::PartialEq>() {}
/// require::<QuestionOrder>();
/// ```
///
/// A consumer cannot require `PartialOrd` here
/// (´[DESIGN-dec:operation:question-order-place]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: core::cmp::Ord>() {}
/// require::<PathStep>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: core::cmp::PartialOrd>() {}
/// require::<QuestionOrder>();
/// ```
#[derive(Debug)]
pub enum QuestionOrder {
    /// The remaining requests cannot change this place.
    Settled(SettledPlace),
    /// An earlier request can still change the place.
    Unsettled,
}

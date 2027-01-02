//! Closing duties and the evidence left after closing (´[DESIGN-def:operation:settlement]´).

use core::fmt;

/// The state of a close in a session binding or an outstanding duty.
/// Reading this state grants no permission to drive the close
/// (´[DESIGN-sig:operation:native-sink]´),
/// (´[DESIGN-def:operation:settlement]´).
///
/// ```
/// use pn_operation_account::*;
/// fn inspect(value: &CloseAuthority) {
///     match value {
///         CloseAuthority::Unentered => (),
///         CloseAuthority::Entered => (),
///         CloseAuthority::Ended => (),
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_operation_account::*;
/// fn inspect(value: &CloseAuthority) {
///     match value {
///         CloseAuthority::Unentered => (),
///         CloseAuthority::Entered => (),
///     }
/// }
/// ```
///
/// Equality and copying of this closed choice
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CloseAuthority {
    /// The authorized close has yet to begin.
    Unentered,
    /// Only the continuation of the close already entered can proceed.
    Entered,
    /// The close has ended and cannot be tried again.
    Ended,
}

/// The duties beside a value, where none was acquired or all have been settled
/// (´[DESIGN-def:operation:settlement]´).
///
/// A finished extract and a close state can be copied and shared
/// (´[DESIGN-dec:compatibility:public-offered-traits]´),
/// (´[DESIGN-dec:compatibility:public-thread-promises]´).
///
/// ```
/// use pn_operation_account::*;
/// fn evidence<T: Eq + Copy + Send + Sync>() {}
/// evidence::<SettlementExtract>();
/// evidence::<CloseAuthority>();
/// assert_ne!(SettlementExtract::NoneAcquired, SettlementExtract::AllSettled);
/// ```
///
/// ```
/// use pn_operation_account::*;
/// fn inspect(value: &SettlementExtract) {
///     match value {
///         SettlementExtract::NoneAcquired => (),
///         SettlementExtract::AllSettled => (),
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_operation_account::*;
/// fn inspect(value: &SettlementExtract) {
///     match value {
///         SettlementExtract::NoneAcquired => (),
///     }
/// }
/// ```
///
/// Equality and copying of this closed choice
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SettlementExtract {
    /// The question acquired no duty.
    NoneAcquired,
    /// Every acquired duty has been settled.
    AllSettled,
}

/// The duties of a question as they stand at this reading
/// (´[DESIGN-def:operation:settlement]´).
///
/// ```
/// use pn_operation_account::*;
/// fn inspect(value: &Settlement<()>) {
///     match value {
///         Settlement::NoneAcquired => (),
///         Settlement::AllSettled => (),
///         Settlement::Outstanding(_) => (),
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_operation_account::*;
/// fn inspect(value: &Settlement<()>) {
///     match value {
///         Settlement::NoneAcquired => (),
///         Settlement::AllSettled => (),
///     }
/// }
/// ```
///
/// A settlement cannot be cloned with its retained duties
/// (´[DESIGN-sig:operation:settle]´).
///
/// ```
/// use pn_operation_account::*;
/// fn need<T: Clone>() {}
/// need::<CloseAuthority>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn need<T: Clone>() {}
/// need::<Settlement<()>>();
/// ```
///
/// The caller cannot demand equality of `Settlement<()>`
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
/// compare::<Settlement<()>>();
/// ```
pub enum Settlement<O> {
    /// The question acquired no duty.
    NoneAcquired,
    /// Every acquired duty has been settled.
    AllSettled,
    /// The library lends a nonempty list in no promised order.
    Outstanding(Vec<Outstanding<O>>),
}

/// One outstanding duty, even after its close has ended
/// (´[DESIGN-def:operation:settlement]´).
///
/// This entry stores the owner and the close authority. Only the authority is lent here.
/// The entry still owes the identity and origin of the duty, phase, actual acceptance,
/// return and release evidence, any acquisition or use cause and any separate close cause
/// (´[DESIGN-def:operation:settlement]´).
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
/// need::<Outstanding<()>>();
/// ```
///
/// A caller cannot construct an entry from its private contents
/// (´[DESIGN-def:operation:settlement]´).
///
/// ```
/// use pn_operation_account::*;
/// fn retain(entry: Outstanding<()>) -> Outstanding<()> { entry }
/// ```
///
/// ```compile_fail,E0451
/// use pn_operation_account::*;
/// fn retain(entry: Outstanding<()>) -> Outstanding<()> { Outstanding { ..entry } }
/// ```
///
/// The caller cannot demand equality of `Outstanding<()>`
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
/// compare::<Outstanding<()>>();
/// ```
pub struct Outstanding<O> {
    // Justified: The facility retains its duty evidence until settlement is driven.
    #[expect(dead_code, reason = "Settlement driving awaits the provider")]
    owner: O,
    authority: CloseAuthority,
}

impl<O> Outstanding<O> {
    /// The remaining authority over the close, as data
    /// (´[DESIGN-def:operation:settlement]´).
    ///
    /// ```
    /// use pn_operation_account::*;
    /// fn state<T>(entry: &Outstanding<T>) -> CloseAuthority { entry.authority() }
    /// ```
    #[must_use]
    // Justified: The contract gives a stored reading alone.
    #[expect(clippy::missing_const_for_fn, reason = "Only a stored reading is promised")]
    pub fn authority(&self) -> CloseAuthority {
        self.authority
    }
}

impl<O> fmt::Debug for Settlement<O> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::unwritten((self, formatter))
    }
}

impl<O> fmt::Debug for Outstanding<O> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::unwritten((self, formatter))
    }
}

#[cfg(test)]
mod tests {
    //! Remaining authority at an open duty (´[DESIGN-def:operation:settlement]´).

    use super::*;

    /// Each reading names the exact state retained by the owner.
    /// ´test:unit:outstanding-lends-each-close-state´
    #[test]
    fn outstanding_lends_each_close_state() {
        let duty = |authority| Outstanding { owner: (), authority };
        assert_eq!(duty(CloseAuthority::Unentered).authority(), CloseAuthority::Unentered);
        assert_eq!(duty(CloseAuthority::Entered).authority(), CloseAuthority::Entered);
        assert_eq!(duty(CloseAuthority::Ended).authority(), CloseAuthority::Ended);
    }
}

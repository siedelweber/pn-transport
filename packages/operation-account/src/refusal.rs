//! An identity for selecting a retained refusal
//! (´[DESIGN-dec:operation:export-after-refusal]´).

use core::fmt;

use crate::unwritten;

/// The identity of one refusal
///
/// Two identities are equal exactly when they designate the same refusal,
/// even across requests. A copy and a comparison each take constant work.
/// Keeping a copy keeps no snapshot, input, duty or loan alive.
/// Only the library creates an identity. Its text shows no number.
/// (´[DESIGN-dec:operation:export-after-refusal]´).
///
/// ```
/// use pn_operation_account::*;
/// fn keep(id: &RefusalIdentity) -> RefusalIdentity { id.clone() }
/// ```
///
/// ```compile_fail,E0451
/// use pn_operation_account::*;
/// fn make() -> RefusalIdentity { RefusalIdentity { token: std::sync::Arc::new(()) } }
/// ```
///
/// A caller cannot require `Copy` of this type
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Clone>() {}
/// require::<RefusalIdentity>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: Copy>() {}
/// require::<RefusalIdentity>();
/// ```
///
/// A caller cannot require `PartialOrd` of this type
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Eq>() {}
/// require::<RefusalIdentity>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: PartialOrd>() {}
/// require::<RefusalIdentity>();
/// ```
///
/// A caller cannot require `core::hash::Hash` of this type
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Eq>() {}
/// require::<RefusalIdentity>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: core::hash::Hash>() {}
/// require::<RefusalIdentity>();
/// ```
#[derive(Clone)]
pub struct RefusalIdentity {
    token: std::sync::Arc<()>,
}

impl PartialEq for RefusalIdentity {
    fn eq(&self, other: &Self) -> bool {
        unwritten((&self.token, &other.token))
    }
}

impl Eq for RefusalIdentity {}

impl fmt::Debug for RefusalIdentity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        unwritten((self, formatter))
    }
}

#[cfg(test)]
impl RefusalIdentity {
    /// An isolated token for checking storage (´[DESIGN-dec:operation:export-after-refusal]´).
    #[must_use]
    pub fn fixture() -> Self {
        Self {
            token: std::sync::Arc::new(()),
        }
    }
}

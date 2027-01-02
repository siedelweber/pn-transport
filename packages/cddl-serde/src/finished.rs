//! Certified CDDL roots (´[DESIGN-sig:cddl:finished-reading]´).

use crate::{authored, operation::SizeRefusal};
use core::fmt;

/// A finished document (´[DESIGN-sig:cddl:finished-reading]´).
pub struct Cddl {
    content: authored::Cddl,
}

impl Cddl {
    /// Lends the certified content (´[DESIGN-sig:cddl:finished-reading]´).
    #[must_use]
    pub fn content(&self) -> &authored::Cddl {
        &self.content
    }

    /// Gives up certification and returns the editable content (´[DESIGN-sig:cddl:finished-reading]´).
    #[must_use]
    pub fn into_authored(self) -> authored::Cddl {
        self.content
    }
}

/// A finished type fragment (´[DESIGN-sig:cddl:finished-reading]´).
pub struct TypeFragment {
    content: authored::TypeFragment,
}

impl TypeFragment {
    /// Lends the certified content (´[DESIGN-sig:cddl:finished-reading]´).
    #[must_use]
    pub fn content(&self) -> &authored::TypeFragment {
        &self.content
    }

    /// Gives up certification and returns the editable content (´[DESIGN-sig:cddl:finished-reading]´).
    #[must_use]
    pub fn into_authored(self) -> authored::TypeFragment {
        self.content
    }

    /// Lends the single finished alternative when there is exactly one (´[DESIGN-sig:cddl:finished-reading]´).
    #[must_use]
    pub fn sole_type1(&self) -> Option<Type1Ref<'_>> {
        match self.content.body.alternatives.get().as_slice() {
            [content] => Some(Type1Ref { content }),
            _ => None,
        }
    }
}

/// A finished group fragment (´[DESIGN-sig:cddl:finished-reading]´).
pub struct GroupFragment {
    content: authored::GroupFragment,
}

impl GroupFragment {
    /// Lends the certified content (´[DESIGN-sig:cddl:finished-reading]´).
    #[must_use]
    pub fn content(&self) -> &authored::GroupFragment {
        &self.content
    }

    /// Gives up certification and returns the editable content (´[DESIGN-sig:cddl:finished-reading]´).
    #[must_use]
    pub fn into_authored(self) -> authored::GroupFragment {
        self.content
    }
}

/// A finished Type1 of its own (´[DESIGN-sig:cddl:finished-reading]´).
pub struct Type1 {
    content: authored::Type1,
}

impl Type1 {
    /// Lends the certified content (´[DESIGN-sig:cddl:finished-reading]´).
    #[must_use]
    pub fn content(&self) -> &authored::Type1 {
        &self.content
    }

    /// Gives up certification and returns the editable content (´[DESIGN-sig:cddl:finished-reading]´).
    #[must_use]
    pub fn into_authored(self) -> authored::Type1 {
        self.content
    }
}

/// The sole Type1 on loan from a finished type fragment (´[DESIGN-sig:cddl:finished-reading]´).
pub struct Type1Ref<'a> {
    content: &'a authored::Type1,
}

impl<'a> Type1Ref<'a> {
    /// Lends the sole Type1 for the fragment's loan (´[DESIGN-sig:cddl:finished-reading]´).
    #[must_use]
    pub fn content(&self) -> &'a authored::Type1 {
        self.content
    }
}

// Both sides compare just the Type1 (´[DESIGN-def:cddl:round-trip-guarantees]´).
impl PartialEq<&Type1> for Type1Ref<'_> {
    fn eq(&self, other: &&Type1) -> bool {
        crate::unwritten((self, other))
    }
}

impl PartialEq<Type1Ref<'_>> for &Type1 {
    fn eq(&self, other: &Type1Ref<'_>) -> bool {
        crate::unwritten((self, other))
    }
}

// The owned result of copying the sole Type1 is a finished Type1 (´[DESIGN-dec:cddl:plain-held-model-operations]´).
macro_rules! held {
    ($root:ty, $owned:ty) => {
        impl fmt::Debug for $root {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                crate::unwritten((self, formatter))
            }
        }

        impl PartialEq for $root {
            fn eq(&self, other: &Self) -> bool {
                crate::unwritten((self, other))
            }
        }

        impl Eq for $root {}

        impl $root {
            /// Copies the finished content into an owned root (´[DESIGN-dec:cddl:plain-held-model-operations]´).
            ///
            /// # Errors
            ///
            /// The allocation size must fit the host interface (´[DESIGN-sig:cddl:plain-model-outputs]´).
            pub fn try_copy(&self) -> Result<$owned, SizeRefusal> {
                crate::unwritten(self)
            }

            /// Prints compact faithful text (´[DESIGN-dec:cddl:plain-held-model-operations]´).
            ///
            /// # Errors
            ///
            /// The allocation size must fit the host interface (´[DESIGN-sig:cddl:plain-model-outputs]´).
            pub fn print_compact(&self) -> Result<String, SizeRefusal> {
                crate::unwritten(self)
            }

            /// Emits compact faithful text to a receiver (´[DESIGN-sig:cddl:plain-model-outputs]´).
            ///
            /// # Errors
            ///
            /// Stops at the first receiver failure and returns it after emitting a prefix.
            pub fn print_compact_to<E>(&self, receive: &mut impl FnMut(&str) -> Result<(), E>) -> Result<(), E> {
                crate::unwritten((self, receive))
            }
        }
    };
}

held!(Cddl, Cddl);
held!(TypeFragment, TypeFragment);
held!(GroupFragment, GroupFragment);
held!(Type1, Type1);
held!(Type1Ref<'_>, Type1);

#[cfg(test)]
#[path = "held.rs"]
mod tests;

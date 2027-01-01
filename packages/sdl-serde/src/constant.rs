//! Constants in a finished model (´[DESIGN-sig:sdlserde:constant-view]´).

use crate::authored;

/// A variable-free constant (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct ConstValue {
    content: Content,
}

// Justified: No reading, build, copy or event recovery constructs these constants yet.
#[expect(dead_code, reason = "No public entry constructs a finished constant yet")]
enum Content {
    Integer(String),
    Float(String),
    String(String),
    Boolean(bool),
    Null,
    Enum(String),
    List(Vec<ConstValue>),
    Object(Vec<(String, ConstValue)>),
}

nested_debug!(ConstValue, ConstView<'_>, ConstItems<'_>, ConstMembers<'_>,);

impl ConstValue {
    #[cfg(test)]
    pub(crate) const fn null_for_test() -> Self {
        Self { content: Content::Null }
    }

    /// Lends the selected alternative for the duration of the loan of the constant (´[DESIGN-sig:sdlserde:constant-view]´).
    #[must_use]
    pub fn view(&self) -> ConstView<'_> {
        crate::unwritten(&self.content)
    }

    /// Gives up this root with its content intact (´[DESIGN-dec:sdlserde:finished-model-change]´).
    #[must_use]
    pub fn into_authored(self) -> authored::ConstValue {
        crate::unwritten(self)
    }
}

/// A constant seen through a shared loan (´[DESIGN-sig:sdlserde:constant-view]´).
pub enum ConstView<'a> {
    /// Exact integer lexeme.
    Integer(&'a str),
    /// Exact floating lexeme.
    Float(&'a str),
    /// Decoded text.
    String(&'a str),
    /// Truth value.
    Boolean(bool),
    /// Explicit null.
    Null,
    /// Enumeration name.
    Enum(&'a str),
    /// Items in occurrence order.
    List(ConstItems<'a>),
    /// Members in occurrence order, including repeated names.
    Object(ConstMembers<'a>),
}

/// Remaining list items in retained order (´[DESIGN-sig:sdlserde:constant-view]´).
pub struct ConstItems<'a> {
    remaining: &'a [ConstValue],
}

impl<'a> Iterator for ConstItems<'a> {
    type Item = &'a ConstValue;

    fn next(&mut self) -> Option<Self::Item> {
        crate::unwritten(self)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.remaining.len();
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for ConstItems<'_> {
    fn len(&self) -> usize {
        self.remaining.len()
    }
}

/// Remaining object members in retained order (´[DESIGN-sig:sdlserde:constant-view]´).
pub struct ConstMembers<'a> {
    remaining: &'a [(String, ConstValue)],
}

impl<'a> Iterator for ConstMembers<'a> {
    type Item = (&'a str, &'a ConstValue);

    fn next(&mut self) -> Option<Self::Item> {
        crate::unwritten(self)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.remaining.len();
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for ConstMembers<'_> {
    fn len(&self) -> usize {
        self.remaining.len()
    }
}

#[cfg(test)]
mod tests {
    //! Remaining counts alone (´[DESIGN-sig:sdlserde:constant-view]´).

    use super::{ConstItems, ConstMembers, ConstValue, Content};

    /// ´test:unit:held-sequences-count-each-occurrence´
    #[test]
    fn held_sequences_count_each_occurrence() {
        let leaf = || ConstValue { content: Content::Null };
        let items = [leaf(), leaf()];
        let members = [("a".to_owned(), leaf()), ("a".to_owned(), leaf())];
        for count in 0..=2 {
            let list = ConstItems {
                remaining: &items[..count],
            };
            let object = ConstMembers {
                remaining: &members[..count],
            };
            assert_eq!(list.len(), count, "List with {count} items");
            assert_eq!(list.size_hint(), (count, Some(count)), "List bounds for {count} items");
            assert_eq!(object.len(), count, "Object with {count} occurrences");
            assert_eq!(
                object.size_hint(),
                (count, Some(count)),
                "Object bounds for {count} occurrences"
            );
        }
    }
}

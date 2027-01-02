//! Constants in a finished model (´[DESIGN-sig:sdlserde:constant-view]´).

use crate::authored;

/// A variable-free constant (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct ConstValue {
    content: Content,
}

// Justified: Only unit tests construct every alternative of a finished constant.
#[cfg_attr(not(test), expect(dead_code, reason = "No public entry constructs a finished constant yet"))]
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
        match &self.content {
            Content::Integer(text) => ConstView::Integer(text),
            Content::Float(text) => ConstView::Float(text),
            Content::String(text) => ConstView::String(text),
            Content::Boolean(value) => ConstView::Boolean(*value),
            Content::Null => ConstView::Null,
            Content::Enum(text) => ConstView::Enum(text),
            Content::List(remaining) => ConstView::List(ConstItems { remaining }),
            Content::Object(remaining) => ConstView::Object(ConstMembers { remaining }),
        }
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
    //! Constant loans and remaining counts (´[DESIGN-sig:sdlserde:constant-view]´).

    use super::{ConstItems, ConstMembers, ConstValue, ConstView, Content};

    /// ´test:unit:views-lend-the-held-content´
    #[test]
    fn views_lend_the_held_content() {
        let value = ConstValue {
            content: Content::Float("-1.20e+3".into()),
        };
        assert!(
            matches!((&value.content, value.view()), (Content::Float(text), ConstView::Float(loan)) if core::ptr::eq(text.as_str(), loan)),
            "Float loan"
        );
        let value = ConstValue {
            content: Content::String("RED".into()),
        };
        assert!(
            matches!((&value.content, value.view()), (Content::String(text), ConstView::String(loan)) if core::ptr::eq(text.as_str(), loan)),
            "String loan"
        );
        let value = ConstValue {
            content: Content::Enum("RED".into()),
        };
        assert!(
            matches!((&value.content, value.view()), (Content::Enum(text), ConstView::Enum(loan)) if core::ptr::eq(text.as_str(), loan)),
            "Enum loan"
        );
        for expected in [false, true] {
            let value = ConstValue {
                content: Content::Boolean(expected),
            };
            assert!(
                matches!(value.view(), ConstView::Boolean(actual) if actual == expected),
                "Boolean {expected}"
            );
        }
        assert!(matches!(ConstValue::null_for_test().view(), ConstView::Null), "Explicit null");

        let value = ConstValue {
            content: Content::Integer("123456789012345678901234567890".into()),
        };
        assert!(
            matches!((&value.content, value.view()), (Content::Integer(text), ConstView::Integer(loan)) if core::ptr::eq(text.as_str(), loan)),
            "Exact integer loan"
        );
        let object = ConstValue {
            content: Content::Object(vec![("a".into(), value), ("a".into(), ConstValue::null_for_test())]),
        };
        assert!(
            matches!((&object.content, object.view()), (Content::Object(fields), ConstView::Object(cursor)) if core::ptr::eq(fields.as_slice(), cursor.remaining)),
            "Both occurrences in place"
        );
        let list = ConstValue {
            content: Content::List(vec![object]),
        };
        assert!(
            matches!((&list.content, list.view()), (Content::List(items), ConstView::List(cursor)) if core::ptr::eq(items.as_slice(), cursor.remaining)),
            "Whole list in place"
        );
    }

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

//! Observations on held content (´[DESIGN-sig:cbor:native-view-calls]´).

use std::borrow::Cow;
use std::cmp::Ordering;

use crate::construction::Payload;
use crate::operation::{Natural, SizeRefusal};
use crate::{CertifiedValue, EncodedValue, NativeFloat, NativeMap, NativeReading, NativeValue, SimpleCode, unwritten};

/// One occurrence on loan from its holder (´[DESIGN-sig:cbor:native-view-calls]´).
#[derive(Clone, Copy)]
///
/// A child can outlive the array view while the holder remains on loan
/// (´[DESIGN-sig:cbor:native-view-calls]´).
///
/// ```
/// use pn_cbor_serde::{ArrayView, NativeView};
/// fn first<'a>(parent: ArrayView<'a>) -> Option<NativeView<'a>> {
///     let child = parent.get(0);
///     child
/// }
/// ```
pub struct NativeView<'a> {
    // Justified: The retained operands await their observations.
    #[cfg_attr(not(test), expect(dead_code, reason = "The retained operands have no reader yet"))]
    root: Root<'a>,
}

#[derive(Clone, Copy)]
// Justified: The retained operands await their observations.
#[cfg_attr(not(test), expect(dead_code, reason = "The retained operands have no reader yet"))]
enum Root<'a> {
    Value(&'a Payload),
    Map(&'a NativeMap),
    Certified(&'a CertifiedValue<'a>),
}

/// The kind and payload of a native occurrence (´[DESIGN-listing:cbor:native-views]´).
#[derive(Clone, Copy)]
pub enum NativeContent<'a> {
    /// Unsigned integer.
    Unsigned(u64),
    /// Negative integer with its major-one argument.
    Negative(u64),
    /// Byte string.
    Bytes(BytesView<'a>),
    /// UTF-8 text.
    Text(TextView<'a>),
    /// Array in retained order.
    Array(ArrayView<'a>),
    /// Map in retained order.
    Map(MapView<'a>),
    /// Tag number and its child.
    Tag(u64, NativeView<'a>),
    /// Boolean value.
    Boolean(bool),
    /// Null value.
    Null,
    /// Other simple value.
    Simple(SimpleCode),
    /// Width and float bits.
    Float(NativeFloat),
}

/// The entries of a native map (´[DESIGN-listing:cbor:native-views]´).
#[derive(Clone, Copy)]
pub struct MapView<'a> {
    whole: NativeView<'a>,
    len: usize,
}

/// The elements of a native array (´[DESIGN-listing:cbor:native-views]´).
#[derive(Clone, Copy)]
pub struct ArrayView<'a> {
    whole: NativeView<'a>,
    len: usize,
}

/// A key and value at one position in map order (´[DESIGN-listing:cbor:native-views]´).
#[derive(Clone, Copy)]
pub struct EntryView<'a> {
    ordinal: usize,
    key: NativeView<'a>,
    value: NativeView<'a>,
}

/// The octets of a byte string or backing range (´[DESIGN-sig:cbor:native-view-calls]´).
#[derive(Clone, Copy)]
pub struct BytesView<'a> {
    // Justified: The retained operands await their observations.
    #[cfg_attr(not(test), expect(dead_code, reason = "The retained operands have no reader yet"))]
    pub(super) encoding: &'a EncodedValue<'a>,
}

/// A text payload whose characters can cross segment boundaries (´[DESIGN-sig:cbor:native-view-calls]´).
#[derive(Clone, Copy)]
pub struct TextView<'a> {
    bytes: BytesView<'a>,
}

impl NativeValue {
    /// Lends the root occurrence (´[DESIGN-listing:cbor:native-views]´).
    #[must_use]
    pub fn root(&self) -> NativeView<'_> {
        NativeView {
            root: Root::Value(&self.0),
        }
    }
}

impl NativeMap {
    /// Lends the root map (´[DESIGN-listing:cbor:native-views]´).
    #[must_use]
    pub fn root(&self) -> NativeView<'_> {
        NativeView { root: Root::Map(self) }
    }
}

impl CertifiedValue<'_> {
    /// Lends the root of the certified content (´[DESIGN-listing:cbor:native-views]´).
    #[must_use]
    pub fn root(&self) -> NativeView<'_> {
        NativeView {
            root: Root::Certified(self),
        }
    }
}

impl NativeReading<'_> {
    /// Lends the root of the reading (´[DESIGN-listing:cbor:native-views]´).
    #[must_use]
    pub fn root(&self) -> NativeView<'_> {
        self.value().root()
    }
}

impl<'a> NativeView<'a> {
    /// Gives the kind and its payload (´[DESIGN-sig:cbor:native-view-calls]´).
    #[must_use]
    pub fn content(self) -> NativeContent<'a> {
        unwritten(self)
    }

    /// Compares two presentations in presentation order (´[DESIGN-sig:cbor:native-view-calls]´).
    #[must_use]
    pub fn compare(self, other: NativeView<'_>) -> Ordering {
        unwritten((self, other))
    }

    /// Copies the presentation into an owned value (´[DESIGN-sig:cbor:native-view-calls]´).
    ///
    /// # Errors
    /// Gives a size refusal when the host cannot express the requested allocation
    /// (´[DESIGN-sig:cbor:plain-native-results]´).
    pub fn to_value(self) -> Result<NativeValue, SizeRefusal> {
        unwritten(self)
    }

    /// Gives the faithful encoding of this presentation (´[DESIGN-sig:cbor:native-view-calls]´).
    ///
    /// # Errors
    /// Gives a size refusal when the host cannot express the requested allocation
    /// (´[DESIGN-sig:cbor:plain-native-results]´).
    pub fn encode_faithful(self) -> Result<EncodedValue<'static>, SizeRefusal> {
        unwritten(self)
    }

    /// Lends the payload of a byte string. Text and tagged byte strings give no view.
    /// [`TextView::bytes`] lends the octets of text
    /// (´[DESIGN-sig:cbor:native-view-calls]´).
    #[must_use]
    pub fn bytes(self) -> Option<BytesView<'a>> {
        unwritten(self)
    }
}

impl<'a> ArrayView<'a> {
    /// Gives the number of items (´[DESIGN-sig:cbor:native-view-calls]´).
    #[must_use]
    // Justified: The native view listing gives the count alone.
    #[expect(clippy::len_without_is_empty, reason = "The view contract offers no emptiness call")]
    pub fn len(self) -> usize {
        self.len
    }

    /// Lends the element at this index when present (´[DESIGN-sig:cbor:native-view-calls]´).
    #[must_use]
    pub fn get(self, index: usize) -> Option<NativeView<'a>> {
        unwritten((self, index))
    }

    /// Visits the items in retained order (´[DESIGN-sig:cbor:native-view-calls]´).
    pub fn iter(self) -> impl Iterator<Item = NativeView<'a>> + Send + Sync {
        unwritten::<_, core::iter::Empty<NativeView<'a>>>(self)
    }

    /// Lends the occurrence of the collection (´[DESIGN-sig:cbor:native-view-calls]´).
    #[must_use]
    pub fn whole(self) -> NativeView<'a> {
        self.whole
    }
}

impl<'a> MapView<'a> {
    /// Gives the number of entries (´[DESIGN-sig:cbor:native-view-calls]´).
    #[must_use]
    // Justified: The native view listing gives the count alone.
    #[expect(clippy::len_without_is_empty, reason = "The view contract offers no emptiness call")]
    pub fn len(self) -> usize {
        self.len
    }

    /// Lends the entry at this position when present (´[DESIGN-sig:cbor:native-view-calls]´).
    #[must_use]
    pub fn entry(self, ordinal: usize) -> Option<EntryView<'a>> {
        unwritten((self, ordinal))
    }

    /// Visits the entries in retained order (´[DESIGN-sig:cbor:native-view-calls]´).
    pub fn iter(self) -> impl Iterator<Item = EntryView<'a>> + Send + Sync {
        unwritten::<_, core::iter::Empty<EntryView<'a>>>(self)
    }

    /// Lends all entries with an equal key in retained order (´[DESIGN-sig:cbor:native-view-calls]´).
    ///
    /// # Errors
    /// Gives a size refusal when the host cannot express the requested allocation
    /// (´[DESIGN-sig:cbor:plain-native-results]´).
    pub fn lookup(self, key: NativeView<'_>) -> Result<Vec<EntryView<'a>>, SizeRefusal> {
        unwritten((self, key))
    }

    /// Lends the occurrence of the collection (´[DESIGN-sig:cbor:native-view-calls]´).
    #[must_use]
    pub fn whole(self) -> NativeView<'a> {
        self.whole
    }
}

impl<'a> EntryView<'a> {
    /// Gives the position of this entry (´[DESIGN-sig:cbor:native-view-calls]´).
    #[must_use]
    pub fn ordinal(self) -> usize {
        self.ordinal
    }

    /// Lends the key (´[DESIGN-sig:cbor:native-view-calls]´).
    #[must_use]
    pub fn key(self) -> NativeView<'a> {
        self.key
    }

    /// Lends the value (´[DESIGN-sig:cbor:native-view-calls]´).
    #[must_use]
    pub fn value(self) -> NativeView<'a> {
        self.value
    }
}

impl<'a> BytesView<'a> {
    /// Gives the exact number of octets (´[DESIGN-sig:cbor:native-view-calls]´).
    #[must_use]
    pub fn extent(self) -> Natural {
        unwritten(self)
    }

    /// Lends the payload when it is contiguous (´[DESIGN-sig:cbor:native-view-calls]´).
    #[must_use]
    pub fn contiguous(self) -> Option<&'a [u8]> {
        unwritten(self)
    }

    /// Visits nonempty octet slices in order (´[DESIGN-sig:cbor:native-view-calls]´).
    pub fn segments(self) -> impl Iterator<Item = &'a [u8]> + Send + Sync {
        unwritten::<_, core::iter::Empty<&'a [u8]>>(self)
    }

    /// Borrows contiguous content or copies the parts together (´[DESIGN-sig:cbor:native-view-calls]´).
    ///
    /// # Errors
    /// Gives a size refusal when the host cannot express the requested allocation
    /// (´[DESIGN-sig:cbor:plain-native-results]´).
    pub fn to_contiguous(self) -> Result<Cow<'a, [u8]>, SizeRefusal> {
        unwritten(self)
    }

    /// Lends the requested range when both bounds are valid and ordered (´[DESIGN-sig:cbor:native-view-calls]´).
    #[must_use]
    pub fn range(self, start: Natural, end: Natural) -> Option<BytesView<'a>> {
        unwritten((self, start, end))
    }
}

impl<'a> TextView<'a> {
    /// Gives the exact number of octets (´[DESIGN-sig:cbor:native-view-calls]´).
    #[must_use]
    pub fn extent(self) -> Natural {
        unwritten(self)
    }

    /// Lends the payload when it is contiguous (´[DESIGN-sig:cbor:native-view-calls]´).
    #[must_use]
    pub fn contiguous(self) -> Option<&'a str> {
        unwritten(self)
    }

    /// Visits nonempty octet slices in order (´[DESIGN-sig:cbor:native-view-calls]´).
    pub fn segments(self) -> impl Iterator<Item = &'a [u8]> + Send + Sync {
        unwritten::<_, core::iter::Empty<&'a [u8]>>(self)
    }

    /// Borrows contiguous content or copies the parts together (´[DESIGN-sig:cbor:native-view-calls]´).
    ///
    /// # Errors
    /// Gives a size refusal when the host cannot express the requested allocation
    /// (´[DESIGN-sig:cbor:plain-native-results]´).
    pub fn to_contiguous(self) -> Result<Cow<'a, str>, SizeRefusal> {
        unwritten(self)
    }

    /// Lends the UTF-8 octets (´[DESIGN-sig:cbor:native-view-calls]´).
    #[must_use]
    pub fn bytes(self) -> BytesView<'a> {
        self.bytes
    }
}

#[cfg(test)]
impl NativeView<'_> {
    pub(super) fn points_to_map(self, map: &NativeMap) -> bool {
        matches!(self.root, Root::Map(held) if std::ptr::eq(held, map))
    }

    pub(super) fn points_to_certified(self, value: &CertifiedValue<'_>) -> bool {
        matches!(self.root, Root::Certified(held) if std::ptr::eq(held, value))
    }
}

#[cfg(test)]
mod tests {
    //! Projection of prepared fields (´[DESIGN-dec:cbor:native-observations]´).
    //! These cases check field identity without selecting a child by traversal.

    use super::{ArrayView, EntryView, MapView, NativeView, Root, TextView};
    use crate::{EncodedValue, NativeValue};

    fn same_root(view: NativeView<'_>, owner: &NativeValue) -> bool {
        matches!(view.root, Root::Value(payload) if std::ptr::eq(payload, &raw const owner.0))
    }

    /// The two positions of an entry can have distinct loans.
    /// ´test:unit:native-entry-keeps-key-and-value-apart´
    #[test]
    fn native_entry_keeps_key_and_value_apart() {
        let key = NativeValue::null();
        let value = NativeValue::undefined();
        let entry = EntryView {
            ordinal: 7,
            key: key.root(),
            value: value.root(),
        };
        assert_eq!(entry.ordinal(), 7, "entry ordinal in map order");
        assert!(same_root(entry.key(), &key), "key must point to the key holder");
        assert!(same_root(entry.value(), &value), "value must point to the value holder");
    }

    /// Whole views retain their origin and stored count.
    /// ´test:unit:native-collection-projections-retain-count-and-root´
    #[test]
    fn native_collection_projections_retain_count_and_root() {
        let first = NativeValue::null();
        let second = NativeValue::undefined();
        let array = ArrayView {
            whole: first.root(),
            len: 2,
        };
        let map = MapView {
            whole: second.root(),
            len: 3,
        };
        assert_eq!(array.len(), 2, "array count");
        assert_eq!(map.len(), 3, "entry count");
        assert!(same_root(array.whole(), &first), "array must return its own occurrence");
        assert!(same_root(map.whole(), &second), "map must return its own occurrence");
    }

    /// The octets of a text keep the loan.
    /// ´test:unit:native-text-reuses-the-octet-loan´
    #[test]
    fn native_text_reuses_the_octet_loan() {
        let held = EncodedValue::from("β".as_bytes());
        let text = TextView { bytes: held.bytes() };
        assert!(
            std::ptr::eq(text.bytes().encoding, &raw const held),
            "the octet loan must retain its holder"
        );
    }
}

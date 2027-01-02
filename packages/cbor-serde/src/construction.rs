//! Declared and finished native content (´[DESIGN-dec:cbor:native-content-types]´).

use std::borrow::Cow;
use std::collections::LinkedList;

use crate::{NativeView, operation::Natural, unwritten};

/// Content declared without judging its arguments or payloads (´[DESIGN-sig:cbor:native-draft-constructors]´).
pub struct NativeDraft<'a> {
    declaration: Draft<'a>,
}

// Justified: The retained operands await their observations.
#[expect(dead_code, reason = "The retained operands have no reader yet")]
enum Draft<'a> {
    Unsigned(Natural),
    Negative(Natural),
    Bytes(Cow<'a, [u8]>),
    Text(Cow<'a, str>),
    Utf8(Cow<'a, [u8]>),
    Simple(Natural),
    Float(Natural, Cow<'a, [u8]>),
    Value(NativeValue),
    Map(NativeMap),
    View(NativeView<'a>),
    Group(Groups<NativeDraft<'a>, Natural>),
}

/// A finished native value that owns its content (´[DESIGN-dec:cbor:native-content-types]´).
///
/// An array of finished items takes no draft (´[DESIGN-verif:cbor:native-interface-witnesses]´).
///
/// ```
/// use pn_cbor_serde::{NativeDraft, NativeValue};
/// let _ = NativeValue::array(vec![NativeValue::null()]);
/// ```
///
/// ```compile_fail,E0308
/// use pn_cbor_serde::{NativeDraft, NativeValue};
/// let _ = NativeValue::array(vec![NativeDraft::unsigned(0_u64.into())]);
/// ```
///
/// An array takes the vector itself.
///
/// ```
/// use pn_cbor_serde::{NativeDraft, NativeValue};
/// let _ = NativeValue::array(vec![NativeValue::null()]);
/// ```
///
/// ```compile_fail,E0308
/// use pn_cbor_serde::{NativeDraft, NativeValue};
/// let _ = NativeValue::array(vec![NativeValue::null()].into_iter());
/// ```
///
/// An option has no conversion.
///
/// ```
/// use pn_cbor_serde::{NativeDraft, NativeValue};
/// let _ = NativeValue::from(true);
/// ```
///
/// ```compile_fail,E0277
/// use pn_cbor_serde::{NativeDraft, NativeValue};
/// let _ = NativeValue::from(Some(true));
/// ```
///
/// A vector is accepted directly. A caller with another owner converts it explicitly
/// (´[DESIGN-verif:compatibility:public-held-value-contracts]´).
///
/// ```
/// use pn_cbor_serde::NativeValue;
/// struct Octets(Vec<u8>);
/// impl From<Octets> for Vec<u8> {
///     fn from(value: Octets) -> Self { value.0 }
/// }
/// let _ = NativeValue::bytes(Octets(vec![1]).into());
/// ```
///
/// ```compile_fail,E0308
/// use pn_cbor_serde::NativeValue;
/// struct Octets(Vec<u8>);
/// impl From<Octets> for Vec<u8> {
///     fn from(value: Octets) -> Self { value.0 }
/// }
/// let _ = NativeValue::bytes(Octets(vec![1]));
/// ```
///
/// A view must stay within the loan of its holder (´[DESIGN-sig:cbor:native-view-calls]´).
///
/// ```
/// use pn_cbor_serde::NativeValue;
/// let holder = NativeValue::null();
/// let view = holder.root();
/// let _still_live = view;
/// ```
///
/// ```compile_fail,E0597
/// use pn_cbor_serde::NativeValue;
/// let view = {
///     let holder = NativeValue::null();
///     holder.root()
/// };
/// let _still_live = view;
/// ```
///
/// A shared loan can be cloned. Cloning the owner cannot report a size refusal
/// (´[DESIGN-sig:cbor:native-view-calls]´).
///
/// ```
/// use pn_cbor_serde::NativeValue;
/// fn duplicate<T: Clone>(held: &T) -> T { held.clone() }
/// let value = NativeValue::null();
/// let _ = duplicate(&&value);
/// ```
///
/// ```compile_fail,E0277
/// use pn_cbor_serde::NativeValue;
/// fn duplicate<T: Clone>(held: &T) -> T { held.clone() }
/// let value = NativeValue::null();
/// let _ = duplicate(&value);
/// ```
///
/// A view implements `Clone`. The finished owner has no `Clone` because a copy can fail for size
/// (´[DESIGN-sig:cbor:native-view-calls]´).
///
/// ```
/// use pn_cbor_serde::NativeValue;
/// let value = NativeValue::null();
/// let _ = value.root().clone();
/// ```
///
/// ```compile_fail,E0599
/// use pn_cbor_serde::NativeValue;
/// let value = NativeValue::null();
/// let _ = value.clone();
/// ```
pub struct NativeValue(pub(super) Payload);

// Justified: The retained operands await their observations.
#[cfg_attr(not(test), expect(dead_code, reason = "The retained operands have no reader yet"))]
pub(super) enum Payload {
    Unsigned(u64),
    Negative(u64),
    Boolean(bool),
    Float(NativeFloat),
    Bytes(Vec<u8>),
    Text(String),
    Map(NativeMap),
    Group(Groups<NativeValue, u64>),
    Null,
    Simple(SimpleCode),
}

/// A finished value with a map at the root (´[DESIGN-dec:cbor:native-content-types]´).
pub struct NativeMap {
    entries: Groups<NativeValue, u64>,
}

// Each group owns the original vector or the single tagged child. In preorder,
// each compound child of the same kind of owner leaves its groups in the
// enclosing list. A finished value or map inside a draft keeps its own full
// list. Release crosses that boundary at most once (´[DESIGN-dec:cbor:native-backing]´).
// Splicing keeps each vector without one allocation for all descendants
// (´[DESIGN-dec:cbor:native-finished-constructors]´) (´[DESIGN-rule:execution:plain-value-extent]´).
pub(super) type Groups<T, N> = LinkedList<Group<T, N>>;

pub(super) enum Group<T, N> {
    Array(Vec<T>),
    Map(Vec<(T, T)>),
    Tag(N, T),
}

impl<T, N> Group<T, N> {
    fn store(mut self, take: fn(&mut T) -> Option<&mut Groups<T, N>>) -> Groups<T, N> {
        let mut groups = Groups::new();
        let mut append = |child: &mut T| {
            if let Some(children) = take(child) {
                groups.append(children);
            }
        };
        match &mut self {
            Self::Array(items) => {
                for item in items {
                    append(item);
                }
            }
            Self::Map(entries) => {
                for (key, value) in entries {
                    append(key);
                    append(value);
                }
            }
            Self::Tag(_, child) => append(child),
        }
        groups.push_front(self);
        groups
    }
}

/// The width and retained bits of a native float (´[DESIGN-dec:cbor:native-finished-constructors]´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeFloat {
    /// Binary16 bits.
    Half(u16),
    /// Binary32 bits.
    Single(u32),
    /// Binary64 bits.
    Double(u64),
}

/// A simple value other than a boolean or null (´[DESIGN-dec:cbor:native-finished-constructors]´).
///
/// The constant supplies code 23. The private field excludes a raw octet here.
///
/// ```
/// use pn_cbor_serde::SimpleCode;
/// let code = SimpleCode::UNDEFINED;
/// assert_eq!(code.get(), 23);
/// ```
///
/// ```compile_fail,E0423
/// use pn_cbor_serde::SimpleCode;
/// let code = SimpleCode(23);
/// assert_eq!(code.get(), 23);
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SimpleCode(u8);

impl SimpleCode {
    /// Code 23 (´[DESIGN-def:cbor:native-values-scalars]´).
    pub const UNDEFINED: Self = Self(23);

    /// Gives a code for 0 through 19, 23 and 32 through 255
    /// (´[DESIGN-def:cbor:native-values-scalars]´).
    #[must_use]
    pub const fn new(code: u8) -> Option<Self> {
        crate::unwritten_code(code)
    }

    /// Returns the octet of this code.
    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }
}

impl<'a> NativeDraft<'a> {
    fn groups(&mut self) -> Option<&mut Groups<Self, Natural>> {
        match &mut self.declaration {
            Draft::Group(groups) => Some(groups),
            _ => None,
        }
    }

    /// Declares an unsigned integer (´[DESIGN-sig:cbor:native-draft-constructors]´).
    #[must_use]
    pub fn unsigned(argument: Natural) -> Self {
        Self {
            declaration: Draft::Unsigned(argument),
        }
    }

    /// Gives the integer −1 minus the argument (´[DESIGN-sig:cbor:native-draft-constructors]´).
    #[must_use]
    pub fn negative(argument: Natural) -> Self {
        Self {
            declaration: Draft::Negative(argument),
        }
    }

    /// Takes a byte string (´[DESIGN-sig:cbor:native-draft-constructors]´).
    #[must_use]
    pub fn bytes(payload: Cow<'a, [u8]>) -> Self {
        Self {
            declaration: Draft::Bytes(payload),
        }
    }

    /// Declares text (´[DESIGN-sig:cbor:native-draft-constructors]´).
    #[must_use]
    pub fn text(payload: Cow<'a, str>) -> Self {
        Self {
            declaration: Draft::Text(payload),
        }
    }

    /// Declares octets to be text without checking them (´[DESIGN-sig:cbor:native-draft-constructors]´).
    #[must_use]
    pub fn utf8(payload: Cow<'a, [u8]>) -> Self {
        Self {
            declaration: Draft::Utf8(payload),
        }
    }

    /// Takes the array items in order (´[DESIGN-sig:cbor:native-draft-constructors]´).
    #[must_use]
    pub fn array(items: Vec<NativeDraft<'a>>) -> Self {
        Self {
            declaration: Draft::Group(Group::Array(items).store(Self::groups)),
        }
    }

    /// Declares the map entries in order (´[DESIGN-sig:cbor:native-draft-constructors]´).
    #[must_use]
    pub fn map(entries: Vec<(NativeDraft<'a>, NativeDraft<'a>)>) -> Self {
        Self {
            declaration: Draft::Group(Group::Map(entries).store(Self::groups)),
        }
    }

    /// Gives a tag its number and one child (´[DESIGN-sig:cbor:native-draft-constructors]´).
    #[must_use]
    pub fn tag(number: Natural, child: NativeDraft<'a>) -> Self {
        Self {
            declaration: Draft::Group(Group::Tag(number, child).store(Self::groups)),
        }
    }

    /// Takes a simple code (´[DESIGN-sig:cbor:native-draft-constructors]´).
    #[must_use]
    pub fn simple(code: Natural) -> Self {
        Self {
            declaration: Draft::Simple(code),
        }
    }

    /// Takes the width in bits and the payload with the most significant octet first
    /// (´[DESIGN-sig:cbor:native-draft-constructors]´).
    #[must_use]
    pub fn float(width: Natural, bits: Cow<'a, [u8]>) -> Self {
        Self {
            declaration: Draft::Float(width, bits),
        }
    }
}

impl NativeValue {
    fn groups(&mut self) -> Option<&mut Groups<Self, u64>> {
        match &mut self.0 {
            Payload::Group(groups) => Some(groups),
            Payload::Map(map) => Some(&mut map.entries),
            _ => None,
        }
    }

    /// Gives the integer −1 minus the argument (´[DESIGN-dec:cbor:native-finished-constructors]´).
    #[must_use]
    pub fn negative(argument: u64) -> Self {
        Self(Payload::Negative(argument))
    }

    /// Gives tag 2 or 3 with the minimal magnitude (´[DESIGN-dec:cbor:native-finished-constructors]´).
    #[must_use]
    pub fn big_integer(value: i128) -> Self {
        unwritten(value)
    }

    /// Takes the width and bits of a float (´[DESIGN-dec:cbor:native-finished-constructors]´).
    #[must_use]
    pub fn float(value: NativeFloat) -> Self {
        Self(Payload::Float(value))
    }

    /// Takes a byte string (´[DESIGN-dec:cbor:native-finished-constructors]´).
    #[must_use]
    pub fn bytes(payload: Vec<u8>) -> Self {
        Self(Payload::Bytes(payload))
    }

    /// Takes the array items in order (´[DESIGN-dec:cbor:native-finished-constructors]´).
    #[must_use]
    pub fn array(items: Vec<NativeValue>) -> Self {
        Self(Payload::Group(Group::Array(items).store(Self::groups)))
    }

    /// Gives a tag its number and one child (´[DESIGN-dec:cbor:native-finished-constructors]´).
    #[must_use]
    pub fn tag(number: u64, child: NativeValue) -> Self {
        Self(Payload::Group(Group::Tag(number, child).store(Self::groups)))
    }

    /// Gives the null value (´[DESIGN-dec:cbor:native-finished-constructors]´).
    #[must_use]
    pub fn null() -> Self {
        Self(Payload::Null)
    }

    /// Gives the undefined value (´[DESIGN-dec:cbor:native-finished-constructors]´).
    #[must_use]
    pub fn undefined() -> Self {
        Self(Payload::Simple(SimpleCode::UNDEFINED))
    }

    /// Takes a simple code (´[DESIGN-dec:cbor:native-finished-constructors]´).
    #[must_use]
    pub fn simple(code: SimpleCode) -> Self {
        Self(Payload::Simple(code))
    }
}

impl NativeMap {
    /// Takes the entries in order, preserving repeated keys (´[DESIGN-dec:cbor:native-finished-constructors]´).
    #[must_use]
    pub fn new(entries: Vec<(NativeValue, NativeValue)>) -> Self {
        Self {
            entries: Group::Map(entries).store(NativeValue::groups),
        }
    }
}

impl From<NativeValue> for NativeDraft<'static> {
    fn from(content: NativeValue) -> Self {
        Self {
            declaration: Draft::Value(content),
        }
    }
}

impl From<NativeMap> for NativeDraft<'static> {
    fn from(content: NativeMap) -> Self {
        Self {
            declaration: Draft::Map(content),
        }
    }
}

impl<'a> From<NativeView<'a>> for NativeDraft<'a> {
    fn from(content: NativeView<'a>) -> Self {
        Self {
            declaration: Draft::View(content),
        }
    }
}

impl From<bool> for NativeValue {
    fn from(value: bool) -> Self {
        Self(Payload::Boolean(value))
    }
}

impl From<String> for NativeValue {
    fn from(value: String) -> Self {
        Self(Payload::Text(value))
    }
}

impl From<NativeMap> for NativeValue {
    fn from(value: NativeMap) -> Self {
        Self(Payload::Map(value))
    }
}

macro_rules! unsigned_values {
    ($($kind:ty),+) => {
        $(
            impl From<$kind> for NativeValue {
                fn from(value: $kind) -> Self {
                    Self(Payload::Unsigned(u64::from(value)))
                }
            }
        )+
    };
}

unsigned_values!(u8, u16, u32);

impl From<u64> for NativeValue {
    fn from(value: u64) -> Self {
        Self(Payload::Unsigned(value))
    }
}

macro_rules! converted_values {
    ($($kind:ty),+) => {
        $(
            impl From<$kind> for NativeValue {
                fn from(value: $kind) -> Self {
                    unwritten(value)
                }
            }
        )+
    };
}

converted_values!(i8, i16, i32, i64);

impl From<f32> for NativeValue {
    fn from(value: f32) -> Self {
        Self::float(NativeFloat::Single(value.to_bits()))
    }
}

impl From<f64> for NativeValue {
    fn from(value: f64) -> Self {
        Self::float(NativeFloat::Double(value.to_bits()))
    }
}

impl From<&str> for NativeValue {
    fn from(value: &str) -> Self {
        // The owner must copy the entire lent text (´[DESIGN-dec:cbor:native-content-types]´).
        unwritten(value)
    }
}

impl TryFrom<NativeValue> for NativeMap {
    type Error = NativeValue;

    fn try_from(value: NativeValue) -> Result<Self, Self::Error> {
        unwritten(value)
    }
}

#[cfg(test)]
mod tests {
    //! Stored arguments of native construction (´[DESIGN-listing:cbor:native-construction]´).
    //! These checks inspect declarations and retained bits alone.

    use std::borrow::Cow;

    use super::{Draft, Group, NativeDraft, NativeFloat, NativeMap, NativeValue, Payload, SimpleCode};

    /// Both machine widths keep negative zero and NaN payloads (´[DESIGN-def:cbor:native-values-float-bits]´).
    /// ´test:unit:native-float-conversions-preserve-width-and-bits´
    #[test]
    fn native_float_conversions_preserve_width_and_bits() {
        for bits in [0x8000_0000, 0xffc1_2345] {
            assert!(
                matches!(NativeValue::from(f32::from_bits(bits)).0,
                Payload::Float(NativeFloat::Single(raw)) if raw == bits),
                "binary32 {bits:x}"
            );
        }
        for bits in [0x8000_0000_0000_0000, 0xfff8_7654_3210_abcd] {
            assert!(
                matches!(NativeValue::from(f64::from_bits(bits)).0,
                Payload::Float(NativeFloat::Double(raw)) if raw == bits),
                "binary64 {bits:x}"
            );
        }
    }

    /// Array children precede their siblings and a map key precedes its value.
    /// ´test:unit:native-array-retains-compound-children-in-preorder´
    #[test]
    fn native_array_retains_compound_children_in_preorder() -> Result<(), &'static str> {
        let key = NativeValue::array(vec![1_u64.into()]);
        let value = NativeValue::array(vec![2_u64.into(), 2_u64.into()]);
        let map = NativeMap::new(vec![(key, value)]);
        let outer = NativeValue::array(vec![
            NativeValue::array(vec![0_u64.into()]),
            NativeValue::from(map),
            NativeValue::tag(7, NativeValue::null()),
        ]);
        let Payload::Group(groups) = outer.0 else {
            return Err("missing outer array");
        };
        let mut held = groups.iter();
        assert!(
            matches!(held.next(), Some(Group::Array(items)) if matches!(items.as_slice(),
            [NativeValue(Payload::Group(a)), NativeValue(Payload::Map(m)), NativeValue(Payload::Group(t))]
            if a.is_empty() && m.entries.is_empty() && t.is_empty())),
            "outer child kinds and detached lists"
        );
        assert!(
            matches!(held.next(), Some(Group::Array(items)) if matches!(items.as_slice(),
            [NativeValue(Payload::Unsigned(0))])),
            "first array"
        );
        assert!(
            matches!(held.next(), Some(Group::Map(entries)) if matches!(entries.as_slice(),
            [(NativeValue(Payload::Group(k)), NativeValue(Payload::Group(v)))] if k.is_empty() && v.is_empty())),
            "map with two compound operands"
        );
        assert!(
            matches!(held.next(), Some(Group::Array(items)) if matches!(items.as_slice(),
            [NativeValue(Payload::Unsigned(1))])),
            "array key"
        );
        assert!(
            matches!(held.next(), Some(Group::Array(items)) if matches!(items.as_slice(),
            [NativeValue(Payload::Unsigned(2)), NativeValue(Payload::Unsigned(2))])),
            "array value"
        );
        assert!(
            matches!(held.next(), Some(Group::Tag(7, NativeValue(Payload::Null)))),
            "tag after map"
        );
        assert!(held.next().is_none(), "extra group after tag");
        Ok(())
    }

    /// Deep arrays release across the draft and finished boundary (´[DESIGN-dec:cbor:native-backing]´).
    /// ´test:unit:deep-draft-releases-nested-finished-arrays´
    #[test]
    fn deep_draft_releases_nested_finished_arrays() -> Result<(), &'static str> {
        let depth = 100_000;
        let mut value = NativeValue::null();
        for _ in 0..depth {
            value = NativeValue::array(vec![value]);
        }
        let mut draft = NativeDraft::from(value);
        for _ in 0..depth {
            draft = NativeDraft::array(vec![draft]);
        }
        let Draft::Group(groups) = &draft.declaration else {
            return Err("missing draft arrays");
        };
        assert_eq!(groups.len(), depth, "draft depth");
        let Some(Group::Array(items)) = groups.back() else {
            return Err("missing innermost draft array");
        };
        assert!(
            matches!(items.as_slice(), [NativeDraft { declaration: Draft::Value(NativeValue(Payload::Group(inner))) }]
            if inner.len() == depth),
            "finished arrays retain their own depth"
        );
        drop(draft);
        Ok(())
    }
    use crate::operation::Natural;

    /// Nested drafts retain the supplied vectors, invalid codes and tag numbers.
    /// ´test:unit:draft-groups-retain-unjudged-children´
    #[test]
    fn draft_groups_retain_unjudged_children() -> Result<(), &'static str> {
        let items = vec![NativeDraft::simple(24_u64.into()), NativeDraft::utf8(Cow::Borrowed(&[0xff]))];
        let first = items.as_ptr();
        let array = NativeDraft::array(items);
        let entries = vec![(NativeDraft::unsigned(7_u64.into()), array)];
        let pair = entries.as_ptr();
        let map = NativeDraft::map(entries);
        let draft = NativeDraft::tag(42_u64.into(), map);
        let Draft::Group(groups) = draft.declaration else {
            return Err("expected a compound draft");
        };
        let mut held = groups.iter();
        assert!(
            matches!(held.next(), Some(Group::Tag(number, NativeDraft { declaration: Draft::Group(rest) }))
            if *number == Natural::from(42_u64) && rest.is_empty()),
            "tag number and map child"
        );
        assert!(
            matches!(held.next(), Some(Group::Map(pairs))
            if pairs.as_ptr() == pair && matches!(pairs.as_slice(),
                [(NativeDraft { declaration: Draft::Unsigned(key) }, NativeDraft { declaration: Draft::Group(rest) })]
                if *key == Natural::from(7_u64) && rest.is_empty())),
            "original map pair with array value"
        );
        assert!(
            matches!(held.next(), Some(Group::Array(values))
            if values.as_ptr() == first && matches!(values.as_slice(),
                [NativeDraft { declaration: Draft::Simple(code) }, NativeDraft { declaration: Draft::Utf8(Cow::Borrowed([0xff])) }]
                if *code == Natural::from(24_u64))),
            "array with reserved code and invalid UTF-8"
        );
        assert!(held.next().is_none(), "extra draft group");
        Ok(())
    }

    /// Finished groups retain duplicate keys and both branches in presentation order.
    /// ´test:unit:finished-groups-retain-repeated-keys-and-children´
    #[test]
    fn finished_groups_retain_repeated_keys_and_children() -> Result<(), &'static str> {
        let items = vec![NativeValue::negative(9), NativeValue::null()];
        let first = items.as_ptr();
        let entries = vec![
            (NativeValue::from(true), NativeValue::array(items)),
            (NativeValue::from(true), NativeValue::tag(5, NativeValue::undefined())),
        ];
        let pair = entries.as_ptr();
        let map = NativeMap::new(entries);
        let outer = NativeValue::tag(u64::MAX, NativeValue::from(map));
        let Payload::Group(groups) = outer.0 else {
            return Err("expected a compound value");
        };
        let mut held = groups.iter();
        assert!(
            matches!(held.next(), Some(Group::Tag(u64::MAX, NativeValue(Payload::Map(map))))
            if map.entries.is_empty()),
            "outer tag and map"
        );
        assert!(
            matches!(held.next(), Some(Group::Map(pairs))
            if pairs.as_ptr() == pair && matches!(pairs.as_slice(), [
                (NativeValue(Payload::Boolean(true)), NativeValue(Payload::Group(left))),
                (NativeValue(Payload::Boolean(true)), NativeValue(Payload::Group(right))),
            ] if left.is_empty() && right.is_empty())),
            "both keys and child links"
        );
        assert!(
            matches!(held.next(), Some(Group::Array(values))
            if values.as_ptr() == first && matches!(values.as_slice(),
                [NativeValue(Payload::Negative(9)), NativeValue(Payload::Null)])),
            "first value and item order"
        );
        assert!(
            matches!(
                held.next(),
                Some(Group::Tag(5, NativeValue(Payload::Simple(SimpleCode::UNDEFINED))))
            ),
            "second value and tag child"
        );
        assert!(held.next().is_none(), "extra finished group");
        Ok(())
    }

    /// Draft construction retains the arguments even when validation will fail.
    /// ´test:unit:native-drafts-retain-unjudged-numbers-and-octets´
    #[test]
    fn native_drafts_retain_unjudged_numbers_and_octets() {
        let max = Natural::from(u64::MAX);
        assert!(
            matches!(NativeDraft::unsigned(max.clone()).declaration, Draft::Unsigned(n) if n == max),
            "unsigned argument"
        );
        assert!(
            matches!(NativeDraft::negative(max.clone()).declaration, Draft::Negative(n) if n == max),
            "major-one argument"
        );
        assert!(
            matches!(NativeDraft::simple(24_u64.into()).declaration, Draft::Simple(n) if n == Natural::from(24_u64)),
            "reserved simple code"
        );
        let raw = [0xff];
        assert!(
            matches!(NativeDraft::utf8(Cow::Borrowed(&raw)).declaration, Draft::Utf8(Cow::Borrowed(b)) if b == raw),
            "invalid UTF-8 loan"
        );
        assert!(
            matches!(NativeDraft::bytes(Cow::Owned(vec![0xff])).declaration, Draft::Bytes(Cow::Owned(b)) if b == raw),
            "owned byte"
        );
        assert!(
            matches!(
                NativeDraft::text(Cow::Borrowed("ß")).declaration,
                Draft::Text(Cow::Borrowed("ß"))
            ),
            "borrowed text"
        );
        assert!(
            matches!(NativeDraft::float(8_u64.into(), Cow::Borrowed(&raw)).declaration,
            Draft::Float(n, Cow::Borrowed(bits)) if n == Natural::from(8_u64) && bits == raw),
            "unsupported width and bits"
        );
    }

    /// Finished scalars retain their native kind and bits.
    /// ´test:unit:native-finished-scalars-retain-the-declared-kind´
    #[test]
    fn native_finished_scalars_retain_the_declared_kind() {
        assert!(
            matches!(NativeValue::negative(u64::MAX).0, Payload::Negative(u64::MAX)),
            "lowest ordinary negative"
        );
        assert!(matches!(NativeValue::from(true).0, Payload::Boolean(true)), "boolean");
        assert!(matches!(NativeValue::null().0, Payload::Null), "null");
        assert!(
            matches!(NativeValue::undefined().0, Payload::Simple(code) if code.get() == 23),
            "undefined"
        );
        assert!(
            matches!(NativeValue::simple(SimpleCode::UNDEFINED).0, Payload::Simple(code) if code.get() == 23),
            "explicit simple"
        );
        assert!(
            matches!(
                NativeValue::float(NativeFloat::Half(0x7e01)).0,
                Payload::Float(NativeFloat::Half(0x7e01))
            ),
            "half NaN bits"
        );
        assert!(
            matches!(NativeValue::bytes(vec![0,255]).0, Payload::Bytes(b) if b == [0,255]),
            "binary payload"
        );
        assert!(
            matches!(NativeValue::from(String::from("β")).0, Payload::Text(t) if t == "β"),
            "owned UTF-8"
        );
        for (case, item, expected) in [
            ("byte", NativeValue::from(u8::MAX), 255_u64),
            ("short", NativeValue::from(u16::MAX), 65535),
            ("word", NativeValue::from(u32::MAX), 4_294_967_295),
            ("long", NativeValue::from(u64::MAX), u64::MAX),
        ] {
            assert!(
                matches!(item.0, Payload::Unsigned(n) if n == expected),
                "{case} must retain {expected}"
            );
        }
    }

    /// The map lends its own root (´[DESIGN-listing:cbor:native-views]´).
    /// ´test:unit:native-map-root-lends-held-map´
    #[test]
    fn native_map_root_lends_held_map() {
        let map = NativeMap::new(Vec::new());
        assert!(map.root().points_to_map(&map), "root must lend the map itself");
    }

    /// A draft can retain either a finished owner or its view.
    /// ´test:unit:native-draft-accepts-owned-content-and-a-loan´
    #[test]
    fn native_draft_accepts_owned_content_and_a_loan() {
        let item = NativeValue::null();
        assert!(
            matches!(NativeDraft::from(item.root()).declaration, Draft::View(_)),
            "loan from holder"
        );
        assert!(
            matches!(NativeDraft::from(item).declaration, Draft::Value(NativeValue(Payload::Null))),
            "owned null"
        );
        let map = NativeMap::new(Vec::new());
        assert!(
            matches!(NativeDraft::from(map).declaration, Draft::Map(m) if matches!(m.entries.front(), Some(Group::Map(entries)) if entries.is_empty())),
            "empty map draft"
        );
        let value = NativeValue::from(NativeMap::new(Vec::new()));
        assert!(
            matches!(value.0, Payload::Map(m) if matches!(m.entries.front(), Some(Group::Map(entries)) if entries.is_empty())),
            "empty map value"
        );
    }
}

//! Declared and finished native content (´[DESIGN-dec:cbor:native-content-types]´).

use std::borrow::Cow;

use crate::{NativeView, operation::Natural, unwritten};

/// Content declared without judging its arguments or payloads (´[DESIGN-sig:cbor:native-draft-constructors]´).
pub struct NativeDraft<'a> {
    // Justified: No operation yet reads a draft declaration.
    #[cfg_attr(not(test), expect(dead_code, reason = "Draft judgment awaits its body"))]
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
}

/// A finished native value that owns its content (´[DESIGN-dec:cbor:native-content-types]´).
///
/// An array of finished items takes no draft (´[DESIGN-verif:cbor:native-interface-witnesses]´).
///
/// ```no_run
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
/// ```no_run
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
/// ```no_run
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
/// ```no_run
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
/// ```no_run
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
    Null,
    Simple(SimpleCode),
}

/// A finished value with a map at the root (´[DESIGN-dec:cbor:native-content-types]´).
pub struct NativeMap {
    // Justified: The retained operands await their observations.
    #[cfg_attr(not(test), expect(dead_code, reason = "The retained operands have no reader yet"))]
    entries: Vec<(NativeValue, NativeValue)>,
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
        unwritten(items)
    }

    /// Declares the map entries in order (´[DESIGN-sig:cbor:native-draft-constructors]´).
    #[must_use]
    pub fn map(entries: Vec<(NativeDraft<'a>, NativeDraft<'a>)>) -> Self {
        unwritten(entries)
    }

    /// Gives a tag its number and one child (´[DESIGN-sig:cbor:native-draft-constructors]´).
    #[must_use]
    pub fn tag(number: Natural, child: NativeDraft<'a>) -> Self {
        unwritten((number, child))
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
        unwritten(items)
    }

    /// Gives a tag its number and one child (´[DESIGN-dec:cbor:native-finished-constructors]´).
    #[must_use]
    pub fn tag(number: u64, child: NativeValue) -> Self {
        unwritten((number, child))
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
        unwritten(entries)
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

converted_values!(i8, i16, i32, i64, f32, f64, &str);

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

    use super::{Draft, NativeDraft, NativeFloat, NativeMap, NativeValue, Payload, SimpleCode};
    use crate::operation::Natural;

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
        let map = NativeMap { entries: Vec::new() };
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
        let map = NativeMap { entries: Vec::new() };
        assert!(
            matches!(NativeDraft::from(map).declaration, Draft::Map(m) if m.entries.is_empty()),
            "empty map draft"
        );
        let value = NativeValue::from(NativeMap { entries: Vec::new() });
        assert!(matches!(value.0, Payload::Map(m) if m.entries.is_empty()), "empty map value");
    }
}

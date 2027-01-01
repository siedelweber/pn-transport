//! Retained bytes, readings and forms (´[DESIGN-listing:cbor:native-entry-interface]´).

use crate::operation::{Natural, SizeRefusal};
use crate::{BytesView, NativeValue, unwritten};

/// Finished content with its retained measures (´[DESIGN-sig:cbor:native-entry-calls]´).
///
/// A caller can keep the original but cannot write its private `measures` field.
///
/// ```no_run
/// use pn_cbor_serde::*;
/// fn retain(mut old: CertifiedValue<'static>, replacement: NativeMeasures) -> CertifiedValue<'static> {
///     old
/// }
/// ```
///
/// ```compile_fail,E0616
/// use pn_cbor_serde::*;
/// fn retain(mut old: CertifiedValue<'static>, replacement: NativeMeasures) -> CertifiedValue<'static> {
///     old.measures = replacement;
///     old
/// }
/// ```
///
/// A caller can keep the original but cannot write its private `payloads` field.
///
/// ```no_run
/// use pn_cbor_serde::*;
/// fn retain(mut old: CertifiedValue<'static>, replacement: Vec<&'static [u8]>) -> CertifiedValue<'static> {
///     old
/// }
/// ```
///
/// ```compile_fail,E0616
/// use pn_cbor_serde::*;
/// fn retain(mut old: CertifiedValue<'static>, replacement: Vec<&'static [u8]>) -> CertifiedValue<'static> {
///     old.payloads = replacement;
///     old
/// }
/// ```
pub struct CertifiedValue<'a> {
    // Justified: The retained operands await their observations.
    #[expect(dead_code, reason = "The retained operands have no reader yet")]
    measures: NativeMeasures,
    // Justified: The retained operands await their observations.
    #[expect(dead_code, reason = "The retained operands have no reader yet")]
    payloads: Vec<&'a [u8]>,
}

impl CertifiedValue<'_> {
    /// Gives the retained extent and occurrence count.
    #[must_use]
    pub fn measures(&self) -> NativeMeasures {
        unwritten(self)
    }

    /// Returns the finished value or, on refusal, the reason and the unchanged certified value
    /// (´[DESIGN-sig:cbor:native-entry-calls]´).
    ///
    /// # Errors
    /// Gives a size refusal when the host cannot express the requested allocation
    /// (´[DESIGN-sig:cbor:plain-native-results]´).
    pub fn into_native(self) -> Result<NativeValue, (SizeRefusal, Self)> {
        unwritten(self)
    }
}

/// Exact measures retained by a completed reading or build (´[DESIGN-def:cbor:native-content-forms]´).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NativeMeasures {
    /// Logical extent.
    pub extent: Natural,
    /// Number of occurrences.
    pub occurrences: Natural,
}

/// Certified content beside the complete original bytes (´[DESIGN-sig:cbor:native-entry-calls]´).
///
/// A caller can keep the original but cannot write its private `value` field.
///
/// ```no_run
/// use pn_cbor_serde::*;
/// fn retain(mut old: NativeReading<'static>, replacement: CertifiedValue<'static>) -> NativeReading<'static> {
///     old
/// }
/// ```
///
/// ```compile_fail,E0616
/// use pn_cbor_serde::*;
/// fn retain(mut old: NativeReading<'static>, replacement: CertifiedValue<'static>) -> NativeReading<'static> {
///     old.value = replacement;
///     old
/// }
/// ```
///
/// A caller can keep the original but cannot write its private `encoding` field.
///
/// ```no_run
/// use pn_cbor_serde::*;
/// fn retain(mut old: NativeReading<'static>, replacement: EncodedValue<'static>) -> NativeReading<'static> {
///     old
/// }
/// ```
///
/// ```compile_fail,E0616
/// use pn_cbor_serde::*;
/// fn retain(mut old: NativeReading<'static>, replacement: EncodedValue<'static>) -> NativeReading<'static> {
///     old.encoding = replacement;
///     old
/// }
/// ```
pub struct NativeReading<'a> {
    value: CertifiedValue<'a>,
    encoding: EncodedValue<'a>,
}

impl<'a> NativeReading<'a> {
    /// Lends the certified content.
    #[must_use]
    pub fn value(&self) -> &CertifiedValue<'a> {
        &self.value
    }

    /// Lends the received encoding.
    #[must_use]
    pub fn encoding(&self) -> &EncodedValue<'a> {
        &self.encoding
    }
}

/// Retained octets without a claim about their content (´[DESIGN-sig:cbor:native-entry-calls]´).
///
/// A caller can convert its owner to a vector explicitly as below, or lend a slice of its octets
/// (´[DESIGN-sig:cbor:native-entry-calls]´). The constructor refuses the owner itself
/// (´[DESIGN-verif:compatibility:public-held-value-contracts]´).
///
/// ```no_run
/// use pn_cbor_serde::EncodedValue;
/// struct Octets(Vec<u8>);
/// impl From<Octets> for Vec<u8> {
///     fn from(value: Octets) -> Self { value.0 }
/// }
/// let _ = EncodedValue::from(Vec::from(Octets(vec![1])));
/// ```
///
/// ```compile_fail,E0277
/// use pn_cbor_serde::EncodedValue;
/// struct Octets(Vec<u8>);
/// impl From<Octets> for Vec<u8> {
///     fn from(value: Octets) -> Self { value.0 }
/// }
/// let _ = EncodedValue::from(Octets(vec![1]));
/// ```
pub struct EncodedValue<'a> {
    // Justified: The retained operands await their observations.
    #[cfg_attr(not(test), expect(dead_code, reason = "The retained operands have no reader yet"))]
    backing: Backing<'a>,
}

// Justified: The retained operands await their observations.
#[cfg_attr(not(test), expect(dead_code, reason = "The retained operands have no reader yet"))]
enum Backing<'a> {
    Owned(Vec<u8>),
    Lent(&'a [u8]),
}

impl From<Vec<u8>> for EncodedValue<'static> {
    fn from(bytes: Vec<u8>) -> Self {
        Self {
            backing: Backing::Owned(bytes),
        }
    }
}

impl<'a> From<&'a [u8]> for EncodedValue<'a> {
    fn from(bytes: &'a [u8]) -> Self {
        Self {
            backing: Backing::Lent(bytes),
        }
    }
}

impl<'a> EncodedValue<'a> {
    /// Retains the nonempty segments in order.
    #[must_use]
    pub fn from_segments(segments: Vec<&'a [u8]>) -> Self {
        unwritten(segments)
    }

    /// Lends the complete encoding.
    #[must_use]
    pub fn bytes(&self) -> BytesView<'_> {
        BytesView { encoding: self }
    }
}

/// The form in which content is written or declared (´[DESIGN-sig:cbor:encoding-form]´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Form {
    /// Retains the presentation.
    Faithful,
    /// Uses the selected deterministic profile.
    Deterministic(FormProfile),
}

impl Form {
    /// The deterministic form with the built-in profile.
    pub const DETERMINISTIC: Self = Self::Deterministic(FormProfile::BUILT_IN);
}

/// The complete identifier of a deterministic profile (´[DESIGN-sig:cbor:encoding-form]´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FormProfile(&'static str);

impl FormProfile {
    /// The built-in profile (´[DESIGN-def:documents:wire-identifiers-and-editions]´)
    /// (´[DESIGN-def:documents:wire-identifier-suffix-det]´).
    pub const BUILT_IN: Self = Self("io.github.siedelweber.pntransport.det");

    /// Takes the identifier without judging support.
    #[must_use]
    pub const fn new(identifier: &'static str) -> Self {
        Self(identifier)
    }

    /// Gives the complete profile identifier.
    #[must_use]
    pub const fn identifier(self) -> &'static str {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::{Backing, CertifiedValue, EncodedValue, NativeMeasures, NativeReading};
    use crate::operation::Natural;

    fn sample_reading(bytes: &[u8]) -> NativeReading<'_> {
        NativeReading {
            value: CertifiedValue {
                measures: NativeMeasures {
                    extent: Natural::from(2_u64),
                    occurrences: Natural::from(3_u64),
                },
                payloads: Vec::new(),
            },
            encoding: EncodedValue::from(bytes),
        }
    }

    /// The certified root borrows the stored value (´[DESIGN-listing:cbor:native-views]´).
    /// ´test:unit:certified-root-lends-held-value´
    #[test]
    fn certified_root_lends_held_value() {
        let reading = sample_reading(&[0x82, 1, 2]);
        assert!(
            reading.value.root().points_to_certified(&reading.value),
            "root must lend the certified holder"
        );
    }

    /// The reading projects the root of its own value (´[DESIGN-listing:cbor:native-views]´).
    /// ´test:unit:reading-root-lends-held-value´
    #[test]
    fn reading_root_lends_held_value() {
        let reading = sample_reading(&[0x82, 1, 2]);
        assert!(
            reading.root().points_to_certified(&reading.value),
            "root must lend the value inside the reading"
        );
    }

    /// Checks the two retained inputs and their projections, without framing the octets
    /// (´[DESIGN-sig:cbor:native-entry-calls]´).
    /// A reading lends the two original parts.
    /// ´test:unit:reading-lends-original-parts´
    #[test]
    fn reading_lends_original_parts() {
        let bytes = [0x82, 1, 2];
        let reading = sample_reading(&bytes);
        assert!(
            std::ptr::eq(reading.value(), &raw const reading.value),
            "reading must lend its certificate"
        );
        assert!(
            std::ptr::eq(reading.encoding(), &raw const reading.encoding),
            "reading must lend its original encoding"
        );
        assert!(
            matches!(reading.encoding().backing, Backing::Lent(slice) if std::ptr::eq(slice, bytes.as_slice())),
            "a lent encoding must retain the supplied loan"
        );
        assert!(
            std::ptr::eq(reading.encoding().bytes().encoding, reading.encoding()),
            "the byte view must lend this encoding"
        );
    }

    /// Retaining an owned sequence makes no claim of completeness (´[DESIGN-sig:cbor:native-entry-calls]´).
    /// An encoding takes over incomplete input without framing it.
    /// ´test:unit:owned-encoding-retains-incomplete-bytes´
    #[test]
    fn owned_encoding_retains_incomplete_bytes() {
        let bytes = vec![0x82, 1];
        let start = bytes.as_ptr();
        let held = EncodedValue::from(bytes);
        assert!(
            matches!(held.backing, Backing::Owned(ref data) if data.as_ptr() == start && data == &[0x82, 1]),
            "the incomplete sequence must keep its buffer and both octets"
        );
    }
}

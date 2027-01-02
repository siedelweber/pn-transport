//! CBOR codec and native content.
//!
//! The package has two interfaces. The designed native types at the root are:
//!
//! - Construction: `NativeDraft`, `NativeFloat`, `NativeMap`, `NativeValue`, `SimpleCode`.
//! - Readings, encodings and forms: `CertifiedValue`, `EncodedValue`, `Form`, `FormProfile`, `NativeMeasures`, `NativeReading`.
//! - Errors and their parts: `DraftError`, `DraftObligation`, `FormError`, `FormFailure`, `NativeError`, `ReadError`.
//! - Views and content: `ArrayView`, `BytesView`, `EntryView`, `MapView`, `NativeContent`, `NativeView`, `TextView`.
//!
//! All other root exports except `operation` belong to the existing codec.
//! Its `Value` and `Float` require the `value` feature. The codec's `account` module supplies its budgets
//! with either `serde` or `value`. The `operation` module re-exports shared
//! vocabulary in every selection. Its `Allowance` and `Dimension` differ from
//! the types of the same names in `account`.

mod error;
pub use error::DecodeError;

#[cfg(feature = "serde")]
#[doc(hidden)]
pub use serde_core as serde;

#[cfg(any(feature = "serde", feature = "value"))]
pub mod account;
#[cfg(any(feature = "serde", feature = "value"))]
mod count;
#[cfg(feature = "serde")]
mod de;
#[cfg(feature = "serde")]
mod frame;
#[cfg(feature = "serde")]
mod key;
#[cfg(feature = "serde")]
mod option_event;
#[cfg(feature = "serde")]
mod profile;
#[cfg(feature = "serde")]
mod reference;
#[cfg(feature = "serde")]
mod ser;
#[cfg(feature = "serde")]
mod stream;
#[cfg(feature = "serde")]
#[doc(hidden)]
pub use count::LengthPlan;
#[cfg(all(feature = "serde", feature = "alloc"))]
pub use de::from_owned;
#[cfg(feature = "serde")]
pub use de::{from_profiled_slice, from_seed, from_slice};
#[cfg(feature = "serde")]
pub use frame::Frame;
#[cfg(feature = "serde")]
#[doc(hidden)]
pub use profile::{ChildProfile, Key, Layout, Member, Variant, canonical_key_comparison_work};
#[cfg(feature = "serde")]
pub use profile::{CodecProfile, Error, ErrorKind, Limits, Mode, NonePolicy, Profile, Repr};
#[cfg(feature = "serde")]
pub use reference::{Ref, RefValue};
#[cfg(all(feature = "serde", feature = "alloc"))]
pub use ser::to_vec;
#[cfg(feature = "serde")]
pub use ser::{encoded_profiled_len, to_profiled_slice, to_slice};
#[cfg(feature = "serde")]
#[doc(hidden)]
pub use stream::{ByteSink, StreamCompletion, StreamEncoder, StreamError, StreamFrame, begin_profiled_stream};

#[cfg(feature = "derive")]
/// Generate immutable profile metadata beside serde's Serialize and Deserialize derives.
///
/// Settings `mode`, `repr`, and `none` are mandatory. The attribute accepts
/// `#[field(key = N)]` or `#[field(key = "text")]` on named map members.
/// It rejects serde customizations `rename`, `rename_all`, `skip`, `default`,
/// `flatten`, `tag`, `with`, and every other `#[serde(...)]` setting because
/// the metadata cannot silently disagree with serde's derive for this type
/// when `#[cbor]` is the last attribute macro; member types answer for their
/// own profiles. Generic
/// parameters and lifetimes are accepted when their concrete child types
/// implement [`CodecProfile`]. A declared array with omission rejects a field
/// whose optional shape cannot be seen in its type syntax.
/// Put `#[cbor]` last among attribute macros before serde's derives, so no
/// later macro can change the item after its profile has been computed.
///
/// The generated associated constant validates its metadata during const
/// evaluation, so its panic produces a compile error and cannot be reached
/// by a running program. A generic implementation may be checked only when
/// a concrete use evaluates that constant.
///
/// ```compile_fail
/// use pn_cbor_serde::cbor;
/// #[cbor(mode = "canonical", repr = "map", none = "explicit")]
/// #[derive(serde::Serialize)]
/// struct Missing { value: u8 }
/// ```
/// ```compile_fail
/// use pn_cbor_serde::cbor;
/// #[cbor(mode = "canonical", repr = "map", none = "explicit")]
/// #[derive(serde::Serialize, serde::Deserialize)]
/// struct Duplicate { #[field(key = 1)] a: u8, #[field(key = 1)] b: u8 }
/// ```
/// ```compile_fail
/// use pn_cbor_serde::cbor;
/// #[cbor(mode = "canonical", repr = "map", none = "explicit")]
/// #[derive(serde::Serialize, serde::Deserialize)]
/// struct OutOfOrder { #[field(key = 2)] a: u8, #[field(key = 1)] b: u8 }
/// ```
/// ```compile_fail
/// use pn_cbor_serde::cbor;
/// #[cbor(mode = "canonical", repr = "map", none = "explicit")]
/// #[derive(serde::Serialize, serde::Deserialize)]
/// struct Renamed { #[serde(rename = "x")] value: u8 }
/// ```
/// ```compile_fail
/// use pn_cbor_serde::cbor;
/// #[cbor(mode = "canonical", repr = "map", none = "explicit")]
/// #[derive(serde::Serialize, serde::Deserialize)]
/// #[serde(rename_all = "camelCase")]
/// struct RenameAll { value: u8 }
/// ```
/// ```compile_fail
/// use pn_cbor_serde::cbor;
/// #[cbor(mode = "canonical", repr = "map", none = "explicit")]
/// #[derive(serde::Serialize, serde::Deserialize)]
/// struct Skipped { #[serde(skip)] value: u8 }
/// ```
/// ```compile_fail
/// use pn_cbor_serde::cbor;
/// #[cbor(mode = "canonical", repr = "map", none = "explicit")]
/// #[derive(serde::Serialize, serde::Deserialize)]
/// struct Defaulted { #[serde(default)] value: u8 }
/// ```
/// ```compile_fail
/// use pn_cbor_serde::cbor;
/// #[cbor(mode = "canonical", repr = "map", none = "explicit")]
/// #[derive(serde::Serialize, serde::Deserialize)]
/// struct Flattened { #[serde(flatten)] value: std::collections::BTreeMap<String, u8> }
/// ```
/// ```compile_fail
/// use pn_cbor_serde::cbor;
/// #[cbor(mode = "canonical", repr = "map", none = "explicit")]
/// #[derive(serde::Serialize, serde::Deserialize)]
/// #[serde(tag = "kind")]
/// enum Tagged { One }
/// ```
/// ```compile_fail
/// use pn_cbor_serde::cbor;
/// mod custom {
///     pub fn serialize<S: serde::Serializer>(value: &u8, serializer: S) -> Result<S::Ok, S::Error> {
///         serializer.serialize_u8(*value)
///     }
///     pub fn deserialize<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<u8, D::Error> {
///         <u8 as serde::Deserialize>::deserialize(deserializer)
///     }
/// }
/// #[cbor(mode = "canonical", repr = "map", none = "explicit")]
/// #[derive(serde::Serialize, serde::Deserialize)]
/// struct With { #[serde(with = "custom")] value: u8 }
/// ```
/// ```compile_fail
/// use pn_cbor_serde::cbor;
/// #[cbor(mode = "canonical", repr = "map", none = "explicit")]
/// #[derive(serde::Serialize, serde::Deserialize)]
/// #[serde(deny_unknown_fields)]
/// struct Unknown { value: u8 }
/// ```
/// ```compile_fail
/// use pn_cbor_serde::cbor;
/// #[cbor(mode = "canonical", repr = "map", none = "explicit")]
/// #[derive(serde::Serialize, serde::Deserialize)]
/// #[cfg_attr(all(), cfg_attr(all(), serde(transparent)))]
/// struct Configured(u8);
/// ```
/// ```compile_fail
/// use pn_cbor_serde::cbor;
/// #[cbor(mode = "canonical", repr = "array", none = "explicit")]
/// #[derive(serde::Serialize, serde::Deserialize)]
/// struct Conditional { #[cfg(any())] field: u8 }
/// ```
/// ```compile_fail
/// use pn_cbor_serde::cbor;
/// #[cbor(mode = "canonical", repr = "array", none = "explicit")]
/// #[derive(serde::Serialize, serde::Deserialize)]
/// struct NestedConditional { #[cfg_attr(all(), cfg(any()))] field: u8 }
/// ```
/// ```compile_fail
/// use pn_cbor_serde::cbor;
/// #[cbor(mode = "canonical", repr = "array", none = "explicit")]
/// #[derive(serde::Serialize, serde::Deserialize)]
/// enum ConditionalVariant { #[cfg(any())] Missing, Present }
/// ```
/// ```compile_fail
/// use pn_cbor_serde::cbor;
/// type MaybeByte = Option<u8>;
/// #[cbor(mode = "canonical", repr = "array", none = "omit")]
/// #[derive(serde::Serialize, serde::Deserialize)]
/// struct HiddenOption { value: MaybeByte }
/// ```
pub use pn_document_derive::cbor;

#[cfg(feature = "value")]
#[doc(hidden)]
pub mod decode;
#[cfg(feature = "value")]
#[doc(hidden)]
pub mod encode;
#[cfg(feature = "value")]
pub mod extents;
#[cfg(any(feature = "value", feature = "serde"))]
mod grammar;
#[cfg(feature = "value")]
mod observe;
#[cfg(any(feature = "value", feature = "serde"))]
mod scalar;
#[cfg(feature = "value")]
#[doc(hidden)]
pub mod value;

#[cfg(feature = "value")]
pub use decode::{CanonicalItem, CanonicalUsage, TransportLimits, TransportUsage};
#[cfg(feature = "value")]
pub use encode::{EncodingError, EncodingUsage};
#[cfg(feature = "value")]
pub use error::ValueError;
#[cfg(feature = "value")]
pub use value::{Array, Bytes, Float, FloatWidth, Map, Negative, Simple, Tag, Text, TransferError, Value};

#[cfg(all(feature = "value", any(test, feature = "test-support")))]
#[doc(hidden)]
pub mod test_support;

mod construction;
mod encoding;
mod errors;
mod views;

pub use construction::{NativeDraft, NativeFloat, NativeMap, NativeValue, SimpleCode};
pub use encoding::{CertifiedValue, EncodedValue, Form, FormProfile, NativeMeasures, NativeReading};
pub use errors::{DraftError, DraftObligation, FormError, FormFailure, NativeError, ReadError};
pub use views::{ArrayView, BytesView, EntryView, MapView, NativeContent, NativeView, TextView};

/// Shared vocabulary for facilities with accounted entries (´[DESIGN-def:compatibility:public-homes-pn-operation-account]´).
pub mod operation {
    pub use pn_operation_account::{
        AdapterCall, AdapterKind, Allowance, Amounts, Attempt, AttemptError, AttemptPart, Blocker, CloseAuthority, CommonFinding,
        Completion, CostFormula, CoverageDesignation, CoveragePlace, CoverageRequest, CoverageStatus, CoverageUnit, Curtailment,
        CurtailmentCause, Dimension, Disposition, Ending, EntryRole, Established, EventPlace, ExhaustionProjection,
        HasAcceptance, HasContent, HasExecution, HasValue, HostWorkEntry, InclusionIdentity, InitialSpent, InvalidDescription,
        ItemPlace, Judgment, Limit, Natural, Obligation, Observations, Occurrence, Outcome, Outstanding, PathStep, PhasePosition,
        ProjectedDimension, Projection, Question, QuestionOrder, QuestionScope, Raise, Refusal, RefusalIdentity, Refused,
        RequestOrigin, RequestPlace, RootLevel, ScheduleIdentity, ScopeStep, SettledPlace, Settlement, SettlementExtract,
        SizeRefusal, StopCause, SubjectRoot, SupplierPublication, Usage,
    };
}

// Justified: Only operations awaiting their bodies call this function.
#[expect(clippy::unimplemented, reason = "Native operations await their bodies")]
fn unwritten<T, R>(_operands: T) -> R {
    unimplemented!()
}

// Justified: The constant constructor must judge the supplied code.
#[expect(clippy::unimplemented, reason = "Simple code validation awaits its body")]
const fn unwritten_code(_code: u8) -> ! {
    unimplemented!()
}

// Entry faults show what their calls lend. A draft identifies itself and shows its declaration.
// An encoding shows its octets without interpreting them. Finished content shows its presentation
// (´[DESIGN-dec:cbor:native-debug-text]´).
macro_rules! native_debug {
    ($($kind:ty),+ $(,)?) => {
        $(
            impl core::fmt::Debug for $kind {
                fn fmt(&self, receiver: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                    unwritten((self, receiver))
                }
            }
        )+
    };
}

native_debug!(
    ReadError,
    DraftError,
    FormError,
    NativeDraft<'_>,
    NativeValue,
    NativeMap,
    CertifiedValue<'_>,
    EncodedValue<'_>,
    NativeReading<'_>,
    NativeView<'_>,
    NativeContent<'_>,
    ArrayView<'_>,
    MapView<'_>,
    EntryView<'_>,
    BytesView<'_>,
    TextView<'_>,
);

macro_rules! presentation_equality {
    ($($kind:ty),+ $(,)?) => {
        $(
            impl PartialEq for $kind {
                fn eq(&self, other: &Self) -> bool {
                    unwritten((self, other))
                }
            }
            impl Eq for $kind {}
        )+
    };
}

presentation_equality!(NativeValue, NativeMap, NativeView<'_>);

//! A complete fixed-width digest of held bytes (´[DESIGN-sig:adapters:plain-fixed-digest-call]´).

use core::fmt;

/// Computes the unkeyed BLAKE3 digest of the concatenation of the segments
/// (´[DESIGN-dec:composition:supplied-byte-algorithm-identifier]´).
///
/// The result and the refusal retain nothing of the input
/// (´[DESIGN-dec:adapters:plain-fixed-digest]´).
///
/// # Errors
/// Returns [`InputLengthRefusal`] for a total length outside the algorithm's domain.
///
/// ```no_run
/// use pn_hash::fixed::{Digest, InputLengthRefusal, digest};
///
/// let result: Result<Digest, InputLengthRefusal> = {
///     let part = [1, 2];
///     digest(&[&part, &[], &[3]])
/// };
/// match result {
///     Ok(value) => println!("{} {:?}", value.algorithm(), value.bytes()),
///     Err(reason) => println!("{reason}"),
/// }
/// ```
///
/// A caller lends the octets explicitly (´[DESIGN-verif:compatibility:public-held-value-contracts]´).
///
/// ```no_run
/// use pn_hash::fixed::digest;
///
/// struct Packet(Vec<u8>);
/// impl AsRef<[u8]> for Packet {
///     fn as_ref(&self) -> &[u8] {
///         &self.0
///     }
/// }
///
/// let packet = Packet(vec![1, 2]);
/// let _result = digest(&[packet.as_ref()]);
/// ```
///
/// ```compile_fail,E0308
/// use pn_hash::fixed::digest;
///
/// struct Packet(Vec<u8>);
/// impl AsRef<[u8]> for Packet {
///     fn as_ref(&self) -> &[u8] {
///         &self.0
///     }
/// }
///
/// let packet = Packet(vec![1, 2]);
/// let _result = digest(&[packet]);
/// ```
///
/// The caller lists the parts before the call (´[DESIGN-dec:adapters:plain-fixed-digest]´).
///
/// ```no_run
/// use pn_hash::fixed::digest;
///
/// let parts: &[&[u8]] = &[b"ab", b"cd"];
/// let _result = digest(parts);
/// ```
///
/// A supplied algorithm cannot select the function.
///
/// ```compile_fail,E0061
/// use pn_hash::{fixed::digest, protocol::Algorithm};
///
/// fn supplied<A: Algorithm>(algorithm: A, parts: &[&[u8]]) {
///     let _result = digest(parts, algorithm);
/// }
/// ```
///
/// A caller cannot pass a running state.
///
/// ```compile_fail,E0061
/// use pn_hash::{fixed::digest, protocol::State};
///
/// fn resume<S: State>(state: S, parts: &[&[u8]]) {
///     let _result = digest(parts, state);
/// }
/// ```
///
/// The call has no output buffer operand.
///
/// ```compile_fail,E0061
/// use pn_hash::fixed::digest;
///
/// let mut output = [0_u8; 32];
/// let _result = digest(&[b"abc"], &mut output);
/// ```
///
/// A reader cannot supply the bytes during the call.
///
/// ```compile_fail,E0308
/// use pn_hash::fixed::digest;
/// use std::io::Cursor;
///
/// let mut source = Cursor::new(b"abc");
/// let _result = digest(&mut source);
/// ```
///
/// An iterator over the same parts cannot replace the list.
///
/// ```compile_fail,E0308
/// use pn_hash::fixed::digest;
///
/// let parts: &[&[u8]] = &[b"ab", b"cd"];
/// let _result = digest(parts.iter().copied());
/// ```
///
/// Even a single part needs its outer slice.
///
/// ```compile_fail,E0308
/// use pn_hash::fixed::digest;
///
/// let _result = digest(b"abc");
/// ```
pub fn digest(segments: &[&[u8]]) -> Result<Digest, InputLengthRefusal> {
    super::unwritten(segments)
}

/// Only the library can construct the result. A caller reads the identifier and octets
/// (´[DESIGN-sig:adapters:plain-fixed-digest-call]´).
///
/// ```no_run
/// use pn_hash::fixed::{Digest, InputLengthRefusal, digest};
///
/// let value: Digest = digest(&[b"abc"])?;
/// let _parts = (value.algorithm(), value.bytes());
/// # Ok::<(), InputLengthRefusal>(())
/// ```
///
/// ```compile_fail,E0451
/// use pn_hash::fixed::Digest;
///
/// let _value = Digest { algorithm: "example", bytes: [0; 32] };
/// ```
///
/// A caller can lend the result twice and compare the octets
/// (´[DESIGN-sig:adapters:plain-fixed-digest-call]´).
///
/// ```
/// use pn_hash::fixed::Digest;
///
/// fn same_bytes(left: &Digest, right: &Digest) -> bool {
///     left.bytes() == right.bytes()
/// }
///
/// fn twice(value: &Digest) -> bool {
///     same_bytes(value, value)
/// }
/// ```
///
/// ```compile_fail,E0277
/// use pn_hash::fixed::Digest;
///
/// fn requires_copy<T: Copy>() {}
/// requires_copy::<Digest>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_hash::fixed::Digest;
///
/// fn requires_clone<T: Clone>() {}
/// requires_clone::<Digest>();
/// ```
///
/// ```compile_fail,E0369
/// use pn_hash::fixed::Digest;
///
/// fn same(left: &Digest, right: &Digest) -> bool {
///     left == right
/// }
/// ```
///
/// The library's algorithm identity and its complete output
/// (´[DESIGN-sig:adapters:plain-fixed-digest-call]´)
/// (´[DESIGN-dec:composition:supplied-byte-algorithm-identifier]´).
#[derive(Debug)]
pub struct Digest {
    algorithm: &'static str,
    bytes: [u8; 32],
}

impl Digest {
    /// The identifier of the byte function (´[DESIGN-dec:composition:supplied-byte-algorithm-identifier]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn algorithm(&self) -> &'static str {
        self.algorithm
    }

    /// The complete 32 octets (´[DESIGN-dec:composition:supplied-byte-algorithm-identifier]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn bytes(&self) -> &[u8; 32] {
        &self.bytes
    }
}

/// The library alone constructs the refusal. A caller can compare two refusals
/// (´[DESIGN-sig:adapters:plain-fixed-digest-call]´).
///
/// ```
/// use pn_hash::fixed::InputLengthRefusal;
///
/// fn same(first: &InputLengthRefusal, second: &InputLengthRefusal) -> bool {
///     first == second
/// }
/// ```
///
/// ```compile_fail,E0603
/// let _reason = pn_hash::fixed::InputLengthRefusal;
/// ```
///
/// The complete input length lies outside the selected algorithm's domain
/// (´[DESIGN-sig:adapters:plain-fixed-digest-call]´)
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
#[derive(Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct InputLengthRefusal;

impl fmt::Display for InputLengthRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        super::unwritten((self, formatter))
    }
}

impl core::error::Error for InputLengthRefusal {}

#[cfg(test)]
mod tests {
    //! Stored values and type bounds (´[DESIGN-sig:adapters:plain-fixed-digest-call]´)
    //! (´[DESIGN-dec:compatibility:public-offered-traits]´).

    use super::{Digest, InputLengthRefusal};
    use core::error::Error;

    /// Both outcomes can move between threads and be shared (´[DESIGN-dec:compatibility:public-thread-promises]´).
    /// ´test:unit:both-outcomes-are-send-and-sync´
    #[test]
    fn both_outcomes_are_send_and_sync() {
        fn check<T: Send + Sync>() {}

        check::<Digest>();
        check::<InputLengthRefusal>();
    }

    /// ´test:unit:readings-return-each-stored-identifier-and-array´
    #[test]
    fn readings_return_each_stored_identifier_and_array() {
        for (case, algorithm, bytes) in [("first", "a", [1; 32]), ("second", "b", [2; 32])] {
            let value = Digest { algorithm, bytes };
            assert_eq!(
                value.algorithm(),
                algorithm,
                "{case}: stored identifier (´[DESIGN-sig:adapters:plain-fixed-digest-call]´)"
            );
            assert_eq!(
                value.bytes(),
                &bytes,
                "{case}: stored octets (´[DESIGN-sig:adapters:plain-fixed-digest-call]´)"
            );
        }
    }

    /// ´test:unit:length-refusals-compare-equal-and-have-no-source´
    #[test]
    fn length_refusals_compare_equal_and_have_no_source() {
        let refusal = InputLengthRefusal;
        assert_eq!(
            refusal, InputLengthRefusal,
            "empty reasons agree (´[DESIGN-dec:compatibility:public-offered-traits]´)"
        );
        assert!(
            refusal.source().is_none(),
            "empty cause chain (´[DESIGN-dec:compatibility:public-offered-traits]´)"
        );
    }
}

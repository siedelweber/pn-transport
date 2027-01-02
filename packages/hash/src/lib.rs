//! Independent byte hashing.
//!
//! `pn-adapters` uses [`protocol`] to declare supplied hash algorithms. Document naming uses [`Hasher`]
//! (´def:hash:legacy´). Admission of a supplied algorithm uses [`ByteAlgorithm`] and
//! [`ByteHashState`] and computes no name (´def:hash:built-byte-interface´).

#[cfg(feature = "blake3")]
pub mod fixed;
pub mod protocol;

#[cfg(feature = "blake3")]
mod backend;
#[cfg(feature = "std-adapter")]
mod std_adapter;

#[cfg(feature = "blake3")]
pub use backend::{Blake3Algorithm, Blake3Hasher, Blake3State, DefaultHasher};
#[cfg(feature = "std-adapter")]
pub use std_adapter::StdHasher;

// Justified: Only signatures awaiting their bodies call this function.
#[expect(clippy::unimplemented, reason = "The hashing signatures await their bodies")]
fn unwritten<T>(_operands: T) -> ! {
    unimplemented!()
}

/// Selects an independent byte algorithm and its fixed digest representation.
///
/// `ID` denotes one complete deterministic function, including its mode and output convention, and every digest the
/// algorithm completes has exactly `OUTPUT_LEN` bytes. An outside implementation uses its own identifier and publishes
/// input-byte and expected-digest vectors under it. Implementing these traits does not by itself qualify an
/// algorithm's cost, closure or input domain for library naming.
pub trait ByteAlgorithm {
    /// The fixed digest storage selected by this algorithm.
    type Digest: AsRef<[u8]>;
    /// An implementation-owned failure from state creation or hashing.
    type Error;
    /// A fresh state for one byte sequence.
    type State: ByteHashState<Digest = Self::Digest, Error = Self::Error>;
    /// Immutable algorithm identifier.
    const ID: &'static str;
    /// Number of bytes in one completed digest; it never limits the aggregate input.
    const OUTPUT_LEN: usize;

    /// Starts a fresh independent byte sequence.
    ///
    /// # Errors
    /// Returns the implementation's error, and no state, if a state cannot be started.
    fn start() -> Result<Self::State, Self::Error>;
}

/// Feeds exactly the requested bytes into one consuming hash state.
///
/// Any partition of one input, including explicit empty writes, produces the same digest.
pub trait ByteHashState {
    /// The fixed digest storage selected by this state.
    type Digest: AsRef<[u8]>;
    /// An implementation-owned write or finish failure.
    type Error;

    /// Appends the supplied slice, including an explicit empty slice.
    ///
    /// # Errors
    /// Returns the implementation's error if the write fails. The state then yields no completed digest and is never
    /// resumed as a complete reading; dropping it releases its resources.
    fn write(&mut self, bytes: &[u8]) -> Result<(), Self::Error>;

    /// Consumes the state and produces its one digest.
    ///
    /// # Errors
    /// Returns the implementation's error if finalization fails; the consumed state cannot be finished again.
    fn finish(self) -> Result<Self::Digest, Self::Error>;
}

/// Feeds a value into a selected byte hasher.
pub trait Hash {
    /// Writes the value's bytes to `state`.
    fn hash<H: Hasher>(&self, state: &mut H);
}

/// Appends bytes and returns a non-resetting, 32-byte result.
pub trait Hasher {
    /// Appends `bytes` to the current input.
    fn write(&mut self, bytes: &[u8]);

    /// Returns the current result without resetting the input.
    fn finish(&self) -> [u8; 32];
}

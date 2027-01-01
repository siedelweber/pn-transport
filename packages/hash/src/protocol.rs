//! Byte hashing with an algorithm supplied as a value
//! (´[DESIGN-sig:composition:naming-byte-protocol]´).

use core::fmt::Display;
use std::sync::Arc;

/// One value can start states in sequence or keep several active at once (´[DESIGN-sig:composition:naming-byte-protocol]´).
///
/// A state may hold what the value borrows, independently of the loan used to start it. The binding and naming procedure
/// declare the identifier and width (´[DESIGN-sig:composition:naming-byte-protocol]´).
///
/// A binding can hide the algorithm and run the whole byte protocol within one call
/// (´[DESIGN-sig:adapters:hash-binding]´) (´[DESIGN-sig:composition:naming-byte-protocol]´).
///
/// Shared loans and owners preserve the state type even for an unsized algorithm
/// (´[DESIGN-sig:composition:naming-byte-protocol]´).
///
/// ```
/// use pn_hash::protocol::Algorithm;
/// use std::sync::Arc;
///
/// fn shared<A: Algorithm + ?Sized>(loan: &A, owner: Arc<A>) {
///     fn accepts<S: pn_hash::protocol::State, T: Algorithm<State = S>>(_: T) {}
///     accepts::<A::State, _>(loan);
///     accepts::<A::State, _>(owner);
/// }
/// ```
pub trait Algorithm {
    /// State of a single input.
    type State: State;

    /// Starts a fresh state (´[DESIGN-dec:composition:naming-hash-state]´).
    ///
    /// # Errors
    /// Returns the author's failure if starting fails.
    fn start(&self) -> Result<Self::State, <Self::State as State>::Failure>;
}

impl<T: Algorithm + ?Sized> Algorithm for &T {
    type State = T::State;

    fn start(&self) -> Result<Self::State, <Self::State as State>::Failure> {
        super::unwritten(self)
    }
}

impl<T: Algorithm + ?Sized> Algorithm for Arc<T> {
    type State = T::State;

    fn start(&self) -> Result<Self::State, <Self::State as State>::Failure> {
        super::unwritten(self)
    }
}

/// The author's state for one concatenation of byte slices
/// (´[DESIGN-sig:composition:naming-byte-protocol]´).
///
/// Empty writes and changes of partition preserve the digest. After an error, drop the failed state
/// without calling it again. The library may abandon a state before finishing it
/// (´[DESIGN-dec:composition:naming-hash-state]´).
///
/// Finish consumes the state (´[DESIGN-dec:composition:naming-hash-state]´).
/// The examples check both uses after finish (´[DESIGN-verif:composition:naming-vectors]´).
///
/// ```
/// use pn_hash::protocol::State;
///
/// fn complete<S: State>(mut state: S) -> Result<S::Digest, S::Failure> {
///     state.write(b"")?;
///     state.write(b"abc")?;
///     state.finish()
/// }
/// ```
///
/// A second finish uses the moved state.
///
/// ```compile_fail,E0382
/// use pn_hash::protocol::State;
///
/// fn twice<S: State>(state: S) -> Result<S::Digest, S::Failure> {
///     state.finish()?;
///     state.finish()
/// }
/// ```
///
/// Appending also needs the state that finish consumed.
///
/// ```compile_fail,E0382
/// use pn_hash::protocol::State;
///
/// fn late<S: State>(mut state: S) -> Result<(), S::Failure> {
///     state.finish()?;
///     state.write(b"abc")
/// }
/// ```
pub trait State {
    /// The author's byte-backed output of the declared length.
    type Digest: AsRef<[u8]>;
    /// The failure must provide text. The library takes that text within the failing call
    /// and discards the failure (´[DESIGN-dec:composition:naming-hash-state]´).
    type Failure: Display;

    /// Appends the entire slice (´[DESIGN-dec:composition:naming-hash-state]´).
    ///
    /// # Errors
    /// Returns the author's failure if appending fails.
    fn write(&mut self, bytes: &[u8]) -> Result<(), Self::Failure>;

    /// Consumes the state to complete the digest (´[DESIGN-dec:composition:naming-hash-state]´).
    ///
    /// # Errors
    /// Returns the author's failure if completion fails.
    fn finish(self) -> Result<Self::Digest, Self::Failure>;
}

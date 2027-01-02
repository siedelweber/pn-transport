//! Material and observations shared by erased calls (´[DESIGN-sig:operation:erased-adapters]´).

use crate::{CallFailure, ContentKind, DeliveryForm, RequestedName, SourceEffect};
use core::fmt::{self, Display};
use core::pin::Pin;

/// Future of a local erased call (´[DESIGN-sig:operation:erased-adapters]´).
pub type ErasedFuture<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;

/// Future of a sendable erased call (´[DESIGN-sig:operation:erased-adapters]´).
pub type SendErasedFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Failure that outlives the borrow of the failed call (´[DESIGN-sig:operation:erased-adapters]´).
///
/// Each author supplies the observation of received octets (´[DESIGN-sig:operation:erased-adapters]´).
///
/// ```
/// use pn_adapters::ErasedAdapterFailure;
/// use core::fmt::Display;
/// struct Failure;
/// impl<'s> ErasedAdapterFailure<'s> for Failure {
///     fn phase(&self) -> &(dyn Display + 's) { &"read" }
///     fn subject(&self) -> &(dyn Display + 's) { &"item" }
///     fn detail(&self) -> &(dyn Display + 's) { &"missing" }
///     fn reached(&self) -> Option<&[u8]> { None }
/// }
/// ```
///
/// ```compile_fail,E0046
/// use pn_adapters::ErasedAdapterFailure;
/// use core::fmt::Display;
/// struct Failure;
/// impl<'s> ErasedAdapterFailure<'s> for Failure {
///     fn phase(&self) -> &(dyn Display + 's) { &"read" }
///     fn subject(&self) -> &(dyn Display + 's) { &"item" }
///     fn detail(&self) -> &(dyn Display + 's) { &"missing" }
/// }
/// ```
pub trait ErasedAdapterFailure<'s> {
    /// Lends the failing phase.
    fn phase(&self) -> &(dyn Display + 's);
    /// Lends the subject.
    fn subject(&self) -> &(dyn Display + 's);
    /// Lends the detail.
    fn detail(&self) -> &(dyn Display + 's);
    /// Lends the octets received and kept on failure.
    /// None says that this failure lends no octets. Octets may have arrived.
    fn reached(&self) -> Option<&[u8]>;
}

/// Owner left after a consuming close (´[DESIGN-sig:operation:erased-adapters]´).
pub trait ErasedResidual {}

impl<T: ?Sized> ErasedResidual for T {}

/// Text kept without a loan of the supplier (´[DESIGN-sig:operation:erased-adapters]´).
#[derive(Debug)]
pub struct ErasedEvidence(String);

/// Writes the full evidence text with every format specification (´[DESIGN-sig:operation:erased-adapters]´).
///
/// ```
/// use pn_adapters::{ByteSourceSession, ErasedOpenSource};
/// fn printable<S: ByteSourceSession>(_: &S) where S::Evidence: core::fmt::Display {}
/// fn forward(session: &ErasedOpenSource<'_>) {
///     printable(session);
/// }
/// ```
impl Display for ErasedEvidence {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_ref())
    }
}

impl ErasedEvidence {
    /// Keeps the supplied text.
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    #[must_use]
    pub fn new(text: String) -> Self {
        Self(text)
    }
}

impl AsRef<str> for ErasedEvidence {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// Operands of a source whose scope is already bound (´[DESIGN-sig:operation:erased-adapters]´).
#[derive(Debug)]
pub struct ErasedSourceSelection<'a> {
    /// Kind of the selected material.
    pub content_kind: ContentKind,
    /// How the material arrives.
    pub delivery_form: DeliveryForm,
    /// Permission for effects.
    pub effect_contract: SourceEffect,
    /// Present on a follow.
    pub requested: Option<RequestedName<'a>>,
}

/// Local octets kept with their backing (´[DESIGN-sig:operation:erased-adapters]´).
pub struct ErasedOctets<'s>(Box<dyn AsRef<[u8]> + 's>);

impl<'s> ErasedOctets<'s> {
    /// Keeps the value that lends the octets.
    #[must_use]
    pub fn new<M: AsRef<[u8]> + 's>(value: M) -> Self {
        Self(Box::new(value))
    }
}

impl AsRef<[u8]> for ErasedOctets<'_> {
    fn as_ref(&self) -> &[u8] {
        self.0.as_ref().as_ref()
    }
}

impl fmt::Debug for ErasedOctets<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::unwritten((self, formatter))
    }
}

impl<'s> CallFailure for Box<dyn ErasedAdapterFailure<'s> + 's> {
    type Phase = dyn Display + 's;
    type Subject = dyn Display + 's;
    type Detail = dyn Display + 's;

    fn phase(&self) -> &Self::Phase {
        self.as_ref().phase()
    }

    fn subject(&self) -> &Self::Subject {
        self.as_ref().subject()
    }

    fn detail(&self) -> &Self::Detail {
        self.as_ref().detail()
    }

    fn reached(&self) -> Option<&[u8]> {
        self.as_ref().reached()
    }
}

/// Sendable octets kept with their backing (´[DESIGN-sig:operation:erased-adapters]´).
///
/// A local holder accepts backing shared on one thread. The sendable holder takes movable backing.
///
/// ```
/// use pn_adapters::ErasedOctets;
/// use std::rc::Rc;
/// let data: Rc<[u8]> = Rc::from([9_u8]);
/// let held = ErasedOctets::new(data);
/// assert_eq!(held.as_ref(), &[9]);
/// ```
///
/// ```compile_fail,E0277
/// use pn_adapters::SendErasedOctets;
/// use std::rc::Rc;
/// let data: Rc<[u8]> = Rc::from([9_u8]);
/// let held = SendErasedOctets::new(data);
/// assert_eq!(held.as_ref(), &[9]);
/// ```
pub struct SendErasedOctets<'s>(Box<dyn AsRef<[u8]> + Send + 's>);

impl<'s> SendErasedOctets<'s> {
    /// Keeps the value that lends the octets.
    #[must_use]
    pub fn new<M: AsRef<[u8]> + Send + 's>(value: M) -> Self {
        Self(Box::new(value))
    }
}

impl AsRef<[u8]> for SendErasedOctets<'_> {
    fn as_ref(&self) -> &[u8] {
        self.0.as_ref().as_ref()
    }
}

impl fmt::Debug for SendErasedOctets<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::unwritten((self, formatter))
    }
}

impl<'s> CallFailure for Box<dyn ErasedAdapterFailure<'s> + Send + 's> {
    type Phase = dyn Display + 's;
    type Subject = dyn Display + 's;
    type Detail = dyn Display + 's;

    fn phase(&self) -> &Self::Phase {
        self.as_ref().phase()
    }

    fn subject(&self) -> &Self::Subject {
        self.as_ref().subject()
    }

    fn detail(&self) -> &Self::Detail {
        self.as_ref().detail()
    }

    fn reached(&self) -> Option<&[u8]> {
        self.as_ref().reached()
    }
}

/// Local settlement of outstanding loans (´[DESIGN-sig:operation:erased-adapters]´).
pub trait ErasedLoanSettlement<'s> {
    /// Borrows the settlement owner for the outstanding loans.
    fn settle_loans(&mut self) -> ErasedFuture<'_, Result<(), Box<dyn ErasedAdapterFailure<'s> + 's>>>;
}

/// Sendable settlement of outstanding loans (´[DESIGN-sig:operation:erased-adapters]´).
pub trait SendErasedLoanSettlement<'s>: Send {
    /// Borrows the settlement owner for the outstanding loans.
    fn settle_loans(&mut self) -> SendErasedFuture<'_, Result<(), Box<dyn ErasedAdapterFailure<'s> + Send + 's>>>;
}

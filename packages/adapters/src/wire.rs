//! Complete wire requests and exchange material (´[DESIGN-sig:operation:native-wire]´).

use crate::{CallFailure, OfferedBytes, Returned, SelectedClose, SendSelectedClose};

/// Expected replies (´[DESIGN-sig:operation:native-wire]´).
///
/// `WireReplies` requires a default outside the package (´[DESIGN-sig:operation:adapter-binding]´).
///
/// ```
/// use pn_adapters::WireReplies;
/// fn classify(value: WireReplies) -> u8 {
///     match value {
///         WireReplies::One => 0,
///         WireReplies::Session => 1,
///         _ => 99,
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_adapters::WireReplies;
/// fn classify(value: WireReplies) -> u8 {
///     match value {
///         WireReplies::One => 0,
///         WireReplies::Session => 1,
///     }
/// }
/// ```
#[non_exhaustive]
#[derive(Debug, PartialEq, Eq)]
pub enum WireReplies {
    /// One response.
    One,
    /// Items of a receiving session.
    Session,
}

/// Position within an item (´[DESIGN-sig:operation:native-wire]´).
///
/// `MaterialStatus` divides all cases.
///
/// ```
/// use pn_adapters::MaterialStatus;
/// fn classify(value: MaterialStatus) -> u8 {
///     match value {
///         MaterialStatus::Partial => 0,
///         MaterialStatus::Complete => 1,
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaterialStatus {
    /// The item continues.
    Partial,
    /// The last octets of this item.
    Complete,
}

/// Terminal framing observation (´[DESIGN-sig:operation:native-wire]´).
///
/// `FramingStatus` divides all cases.
///
/// ```
/// use pn_adapters::FramingStatus;
/// fn classify(value: FramingStatus) -> u8 {
///     match value {
///         FramingStatus::Complete => 0,
///         FramingStatus::Incomplete => 1,
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FramingStatus {
    /// Complete framing.
    Complete,
    /// Incomplete framing.
    Incomplete,
}

/// The whole retained request for one exchange (´[DESIGN-sig:operation:native-wire]´).
pub struct WireRequest<'a> {
    bytes: &'a crate::RetainedBytes,
    replies: WireReplies,
}

impl core::fmt::Debug for WireRequest<'_> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::unwritten((self, formatter))
    }
}

impl<'a> WireRequest<'a> {
    /// Lends the whole request.
    #[must_use]
    pub fn bytes(&self) -> OfferedBytes<'a> {
        OfferedBytes::retained(self.bytes)
    }

    /// States which replies the host expects.
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    #[must_use]
    pub fn replies(&self) -> WireReplies {
        match self.replies {
            WireReplies::One => WireReplies::One,
            WireReplies::Session => WireReplies::Session,
        }
    }
}

/// A return from an exchange. In a receiving session every material carries a continuation (´[DESIGN-sig:operation:native-wire]´).
///
/// `ExchangeNext` requires a default outside the package (´[DESIGN-sig:operation:adapter-returns]´).
///
/// ```
/// use pn_adapters::ExchangeNext;
/// fn classify(value: ExchangeNext<(), (), ()>) -> u8 {
///     match value {
///         ExchangeNext::Material { .. } => 0,
///         ExchangeNext::Terminal { .. } => 1,
///         _ => 99,
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_adapters::ExchangeNext;
/// fn classify(value: ExchangeNext<(), (), ()>) -> u8 {
///     match value {
///         ExchangeNext::Material { .. } => 0,
///         ExchangeNext::Terminal { .. } => 1,
///     }
/// }
/// ```
#[non_exhaustive]
pub enum ExchangeNext<M, E, C> {
    /// Material before the terminal return.
    Material {
        /// Response octets.
        octets: M,
        /// Whether the item ends here.
        status: MaterialStatus,
        /// Observed carrier and effect.
        evidence: E,
        /// Token for a receiving session.
        continuation: Option<C>,
    },
    /// Last return of this exchange.
    Terminal {
        /// Final response or control octets for one response.
        octets: Option<M>,
        /// Terminal framing observation.
        framing: FramingStatus,
        /// Observed carrier and effect.
        evidence: E,
    },
}

impl<M, E, C> core::fmt::Debug for ExchangeNext<M, E, C> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::unwritten((self, formatter))
    }
}

/// Durable session observations and the next return (´[DESIGN-sig:operation:native-wire]´).
// Justified: The native signature gives ordinary async methods and has a separate Send interface.
#[expect(async_fn_in_trait, reason = "The native signature has a separate Send twin")]
pub trait ExchangeSession {
    /// Backing that lends the same octets on every call.
    type Material: AsRef<[u8]>;
    /// Owned evidence free of loans and closing duties.
    type Evidence: 'static;
    /// Token lending the same octets on each call.
    type Continuation: AsRef<[u8]>;
    /// Phase observed during reconciliation.
    type Phase: ?Sized;
    /// Progress observed during reconciliation.
    type Progress: ?Sized;
    /// Adapter failure.
    type Failure: CallFailure;

    /// Lends the current phase.
    fn phase(&self) -> &Self::Phase;
    /// Lends durable progress.
    fn progress(&self) -> &Self::Progress;

    /// Borrows the session for one return.
    ///
    /// # Errors
    /// The session stays with its lender on failure.
    async fn next(&mut self) -> Result<ExchangeNext<Self::Material, Self::Evidence, Self::Continuation>, Self::Failure>;
}

/// Send form of `ExchangeSession`. Durable session observations and the next return (´[DESIGN-sig:operation:native-wire]´).
/// (´[DESIGN-sig:operation:erased-adapters]´).
pub trait SendExchangeSession: Send {
    /// Backing that lends the same octets on every call.
    type Material: AsRef<[u8]> + Send;
    /// Owned evidence free of loans and closing duties.
    type Evidence: 'static + Send;
    /// Token lending the same octets on each call.
    type Continuation: AsRef<[u8]> + Send;
    /// Phase observed during reconciliation.
    type Phase: ?Sized;
    /// Progress observed during reconciliation.
    type Progress: ?Sized;
    /// Adapter failure.
    type Failure: CallFailure + Send;

    /// Lends the current phase.
    fn phase(&self) -> &Self::Phase;
    /// Lends durable progress.
    fn progress(&self) -> &Self::Progress;

    /// Borrows the session for one return.
    ///
    /// # Errors
    /// The session stays with its lender on failure.
    fn next(&mut self) -> impl Future<Output = NextResult<Self>> + Send;
}

/// Consumes a wire to begin one exchange session (´[DESIGN-sig:operation:native-wire]´).
///
/// ```
/// use pn_adapters::{AdapterRelease, CallFailure, Returned, Wire, ExchangeSession,
///     ExchangeNext, FramingStatus, WireRequest};
///
/// struct Endpoint<F>(F);
/// impl<F: CallFailure> Wire for Endpoint<F> {
///     type Permission = ();
///     type Session = Self;
///     type Failure = F;
///     type Closing = AdapterRelease;
///
///     async fn begin(self, _: WireRequest<'_>, _: &())
///         -> Result<Self, (F, Returned<Self, Self>)> {
///         Ok(self)
///     }
/// }
///
/// impl<F: CallFailure> ExchangeSession for Endpoint<F> {
///     type Material = Vec<u8>;
///     type Evidence = ();
///     type Continuation = Vec<u8>;
///     type Phase = ();
///     type Progress = ();
///     type Failure = F;
///
///     fn phase(&self) -> &() { &() }
///     fn progress(&self) -> &() { &() }
///     async fn next(&mut self)
///         -> Result<ExchangeNext<Vec<u8>, (), Vec<u8>>, F> {
///         Ok(ExchangeNext::Terminal {
///             octets: None, framing: FramingStatus::Complete, evidence: (),
///         })
///     }
/// }
/// ```
// Justified: The native signature gives ordinary async methods and has a separate Send interface.
#[expect(async_fn_in_trait, reason = "The native signature has a separate Send twin")]
pub trait Wire: Sized {
    /// Destination permission lent by the host.
    type Permission;
    /// Session acquired on success.
    type Session: ExchangeSession<Failure = Self::Failure>;
    /// One failure for begin, the session and close.
    type Failure: CallFailure;
    /// Close selected for this session.
    type Closing: SelectedClose<Self::Session, Self::Failure>;

    /// Transfers the unopened adapter into the call.
    ///
    /// # Errors
    /// Gives the failure beside the owner actually returned.
    async fn begin(
        self,
        request: WireRequest<'_>,
        permission: &Self::Permission,
    ) -> Result<Self::Session, (Self::Failure, Returned<Self, Self::Session>)>;
}

/// Send form of Wire. Consumes a wire to begin one exchange session (´[DESIGN-sig:operation:native-wire]´).
/// (´[DESIGN-sig:operation:erased-adapters]´).
/// (´[DESIGN-sig:operation:source-wire-custody]´).
pub trait SendWire: Sized + Send {
    /// Destination permission lent by the host.
    type Permission: Sync;
    /// Session acquired on success.
    type Session: SendExchangeSession<Failure = Self::Failure>;
    /// One failure for begin, the session and close.
    type Failure: CallFailure + Send;
    /// Close selected for this session.
    type Closing: SendSelectedClose<Self::Session, Self::Failure>;

    /// Transfers the unopened adapter into the call.
    ///
    /// # Errors
    /// Gives the failure beside the owner actually returned.
    fn begin(
        self,
        request: WireRequest<'_>,
        permission: &Self::Permission,
    ) -> impl Future<Output = crate::Begin<Self, Self::Session, Self::Failure>> + Send;
}

type NextResult<S> = Result<
    ExchangeNext<
        <S as SendExchangeSession>::Material,
        <S as SendExchangeSession>::Evidence,
        <S as SendExchangeSession>::Continuation,
    >,
    <S as SendExchangeSession>::Failure,
>;

#[cfg(test)]
mod tests {
    //! Stored request operands (´[DESIGN-sig:operation:native-wire]´).

    use super::{WireReplies, WireRequest};
    use crate::RetainedBytes;
    use std::sync::Arc;

    /// The view keeps the request loan and each reply choice survives repeated reads.
    /// ´test:unit:request-lends-original-backing´
    #[test]
    fn request_lends_original_backing() {
        let first = RetainedBytes(Arc::from(&b"abc"[..]));
        let second = RetainedBytes(Arc::from(&b"xy"[..]));
        let one = WireRequest {
            bytes: &first,
            replies: WireReplies::One,
        };
        let session = WireRequest {
            bytes: &second,
            replies: WireReplies::Session,
        };
        let view = one.bytes();
        assert_eq!(view.as_ref(), b"abc");
        assert!(view.backing.is_some_and(|owner| core::ptr::eq(owner, &raw const first)));
        assert_eq!(one.replies(), WireReplies::One);
        assert_eq!(one.replies(), WireReplies::One);
        assert_eq!(session.bytes().as_ref(), b"xy");
        assert_eq!(session.replies(), WireReplies::Session);
        assert_eq!(session.replies(), WireReplies::Session);
    }
}

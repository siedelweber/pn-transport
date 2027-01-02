//! Hidden wire owners and their sessions (´[DESIGN-sig:operation:erased-adapters]´).

use crate::{
    Closed, ErasedAdapterFailure, ErasedEvidence, ErasedFuture, ErasedOctets, ErasedResidual, ExchangeNext, ExchangeSession,
    OpenSession, Returned, SendErasedFuture, SendErasedOctets, SendExchangeSession, SessionEnd, WireRequest,
};
use core::fmt::Display;

type Failure<'s> = Box<dyn ErasedAdapterFailure<'s> + 's>;
type Residual<'s> = Box<dyn ErasedResidual + 's>;
type Start<'s> = Result<ErasedOpenExchange<'s>, (Failure<'s>, Returned<Box<dyn ErasedWire<'s> + 's>, ErasedOpenExchange<'s>>)>;
type Finish<'s> = Result<Closed<Residual<'s>, ErasedEvidence>, (Failure<'s>, Option<Residual<'s>>)>;

/// Local wire session with its selected close, if any (´[DESIGN-sig:operation:erased-adapters]´).
pub type ErasedOpenExchange<'s> = OpenSession<
    dyn ErasedExchangeConsumeClose<'s> + 's,
    dyn ErasedExchangeRetainedClose<'s> + 's,
    dyn ErasedExchangeSession<'s> + 's,
>;

/// Local wire with hidden owner (´[DESIGN-sig:operation:erased-adapters]´).
pub trait ErasedWire<'s> {
    /// Consumes the unopened owner and reports custody on failure.
    fn begin<'a>(self: Box<Self>, request: WireRequest<'a>) -> ErasedFuture<'a, Start<'s>>
    where
        's: 'a,
        Self: 'a;
}

/// Local session of an erased wire (´[DESIGN-sig:operation:erased-adapters]´).
pub trait ErasedExchangeSession<'s> {
    /// Lends the phase.
    fn phase(&self) -> &(dyn Display + 's);
    /// Lends progress.
    fn progress(&self) -> &(dyn Display + 's);

    /// Borrows the session for its next return.
    fn next<'a>(
        &'a mut self,
    ) -> ErasedFuture<'a, Result<ExchangeNext<ErasedOctets<'s>, ErasedEvidence, ErasedOctets<'s>>, Failure<'s>>>;
}

/// Consuming close of an erased wire session (´[DESIGN-sig:operation:erased-adapters]´).
pub trait ErasedExchangeConsumeClose<'s>: ErasedExchangeSession<'s> {
    /// Takes the session and returns any residual owner.
    fn close(self: Box<Self>) -> ErasedFuture<'s, Finish<'s>>
    where
        Self: 's;
}

/// Close of an erased wire session kept in its cell (´[DESIGN-sig:operation:erased-adapters]´).
pub trait ErasedExchangeRetainedClose<'s>: ErasedExchangeSession<'s> {
    /// Leaves the session in its cell on either outcome.
    fn close_retained(&mut self) -> ErasedFuture<'_, Result<ErasedEvidence, Failure<'s>>>;
}

impl<'s> ErasedOpenExchange<'s> {
    /// Closes through the cell that keeps the open session (´[DESIGN-sig:operation:erased-adapters]´).
    /// A failure is inside an outcome. The question mark cannot forward it directly.
    pub fn close(cell: &mut Option<Self>) -> ErasedFuture<'_, SessionEnd<Residual<'s>, ErasedEvidence, Failure<'s>>> {
        crate::unwritten(cell)
    }
}

impl<'s> ExchangeSession for ErasedOpenExchange<'s> {
    type Material = ErasedOctets<'s>;
    type Evidence = ErasedEvidence;
    type Continuation = ErasedOctets<'s>;
    type Phase = dyn Display + 's;
    type Progress = dyn Display + 's;
    type Failure = Failure<'s>;

    fn phase(&self) -> &Self::Phase {
        crate::unwritten(self)
    }

    fn progress(&self) -> &Self::Progress {
        crate::unwritten(self)
    }

    // Justified: The local session may retain a non-Send author across the call.
    #[expect(clippy::future_not_send, reason = "Local sessions admit non-Send owners")]
    // Justified: The native call is asynchronous and its forwarding body is still unwritten.
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The session signature awaits its forwarding body"
    )]
    async fn next(&mut self) -> Result<ExchangeNext<ErasedOctets<'s>, ErasedEvidence, ErasedOctets<'s>>, Self::Failure> {
        crate::unwritten(self)
    }
}

type SendFailure<'s> = Box<dyn ErasedAdapterFailure<'s> + Send + 's>;
type SendResidual<'s> = Box<dyn ErasedResidual + Send + 's>;
type SendStart<'s> = Result<
    SendErasedOpenExchange<'s>,
    (
        SendFailure<'s>,
        Returned<Box<dyn SendErasedWire<'s> + 's>, SendErasedOpenExchange<'s>>,
    ),
>;
type SendFinish<'s> = Result<Closed<SendResidual<'s>, ErasedEvidence>, (SendFailure<'s>, Option<SendResidual<'s>>)>;

/// Sendable wire session with its selected close, if any (´[DESIGN-sig:operation:erased-adapters]´).
pub type SendErasedOpenExchange<'s> = OpenSession<
    dyn SendErasedExchangeConsumeClose<'s> + 's,
    dyn SendErasedExchangeRetainedClose<'s> + 's,
    dyn SendErasedExchangeSession<'s> + 's,
>;

/// Sendable wire with hidden owner (´[DESIGN-sig:operation:erased-adapters]´).
pub trait SendErasedWire<'s>: Send {
    /// Consumes the unopened owner and reports custody on failure.
    fn begin<'a>(self: Box<Self>, request: WireRequest<'a>) -> SendErasedFuture<'a, SendStart<'s>>
    where
        's: 'a,
        Self: 'a;
}

/// Sendable session of an erased wire (´[DESIGN-sig:operation:erased-adapters]´).
pub trait SendErasedExchangeSession<'s>: Send {
    /// Lends the phase.
    fn phase(&self) -> &(dyn Display + 's);
    /// Lends progress.
    fn progress(&self) -> &(dyn Display + 's);

    /// Borrows the session for its next return.
    fn next<'a>(
        &'a mut self,
    ) -> SendErasedFuture<'a, Result<ExchangeNext<SendErasedOctets<'s>, ErasedEvidence, SendErasedOctets<'s>>, SendFailure<'s>>>;
}

/// Sendable consuming close of an erased wire session (´[DESIGN-sig:operation:erased-adapters]´).
pub trait SendErasedExchangeConsumeClose<'s>: SendErasedExchangeSession<'s> {
    /// Takes the session and returns any residual owner.
    fn close(self: Box<Self>) -> SendErasedFuture<'s, SendFinish<'s>>
    where
        Self: 's;
}

/// Sendable close of an erased wire session kept in its cell (´[DESIGN-sig:operation:erased-adapters]´).
pub trait SendErasedExchangeRetainedClose<'s>: SendErasedExchangeSession<'s> {
    /// Leaves the session in its cell on either outcome.
    fn close_retained(&mut self) -> SendErasedFuture<'_, Result<ErasedEvidence, SendFailure<'s>>>;
}

impl<'s> SendErasedOpenExchange<'s> {
    /// Closes through the cell that keeps the open session (´[DESIGN-sig:operation:erased-adapters]´).
    /// A failure is inside an outcome. The question mark cannot forward it directly.
    ///
    /// ```
    /// use pn_adapters::SendErasedOpenExchange;
    /// fn require_send<T: Send>(_: T) {}
    /// fn end(cell: &mut Option<SendErasedOpenExchange<'_>>) {
    ///     require_send(SendErasedOpenExchange::close(cell));
    /// }
    /// ```
    pub fn close(cell: &mut Option<Self>) -> SendErasedFuture<'_, SessionEnd<SendResidual<'s>, ErasedEvidence, SendFailure<'s>>> {
        crate::unwritten(cell)
    }
}

impl<'s> SendExchangeSession for SendErasedOpenExchange<'s> {
    type Material = SendErasedOctets<'s>;
    type Evidence = ErasedEvidence;
    type Continuation = SendErasedOctets<'s>;
    type Phase = dyn Display + 's;
    type Progress = dyn Display + 's;
    type Failure = SendFailure<'s>;

    fn phase(&self) -> &Self::Phase {
        crate::unwritten(self)
    }

    fn progress(&self) -> &Self::Progress {
        crate::unwritten(self)
    }

    // Justified: The native call is asynchronous and its forwarding body is still unwritten.
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The session signature awaits its forwarding body"
    )]
    async fn next(&mut self) -> Result<ExchangeNext<SendErasedOctets<'s>, ErasedEvidence, SendErasedOctets<'s>>, Self::Failure> {
        crate::unwritten(self)
    }
}

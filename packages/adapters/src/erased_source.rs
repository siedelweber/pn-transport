//! Hidden source owners and their sessions (´[DESIGN-sig:operation:erased-adapters]´).

use crate::{
    ByteSourceNext, ByteSourceSession, Closed, ErasedAdapterFailure, ErasedEvidence, ErasedFuture, ErasedOctets, ErasedResidual,
    ErasedSourceSelection, OpenSession, Returned, SendByteSourceSession, SendErasedFuture, SendErasedOctets, SessionEnd,
};
use core::fmt::Display;

type Failure<'s> = Box<dyn ErasedAdapterFailure<'s> + 's>;
type Residual<'s> = Box<dyn ErasedResidual + 's>;
type Start<'s> = Result<ErasedOpenSource<'s>, (Failure<'s>, Returned<Box<dyn ErasedSource<'s> + 's>, ErasedOpenSource<'s>>)>;
type Finish<'s> = Result<Closed<Residual<'s>, ErasedEvidence>, (Failure<'s>, Option<Residual<'s>>)>;

/// Local source session with its selected close, if any (´[DESIGN-sig:operation:erased-adapters]´).
pub type ErasedOpenSource<'s> =
    OpenSession<dyn ErasedSourceConsumeClose<'s> + 's, dyn ErasedSourceRetainedClose<'s> + 's, dyn ErasedSourceSession<'s> + 's>;

/// Local source with hidden owner (´[DESIGN-sig:operation:erased-adapters]´).
pub trait ErasedSource<'s> {
    /// Lends the scope beyond begin.
    fn scope(&self) -> &'s (dyn Display + 's);

    /// Consumes the unopened owner and reports custody on failure.
    fn begin<'a>(self: Box<Self>, selection: ErasedSourceSelection<'a>) -> ErasedFuture<'a, Start<'s>>
    where
        's: 'a,
        Self: 'a;
}

/// Local session of an erased source (´[DESIGN-sig:operation:erased-adapters]´).
pub trait ErasedSourceSession<'s> {
    /// Lends the phase.
    fn phase(&self) -> &(dyn Display + 's);
    /// Lends progress.
    fn progress(&self) -> &(dyn Display + 's);

    /// Borrows the session for its next return.
    fn next<'a>(
        &'a mut self,
    ) -> ErasedFuture<'a, Result<ByteSourceNext<ErasedOctets<'s>, ErasedEvidence, ErasedOctets<'s>, ErasedOctets<'s>>, Failure<'s>>>;
}

/// Consuming close of an erased source session (´[DESIGN-sig:operation:erased-adapters]´).
pub trait ErasedSourceConsumeClose<'s>: ErasedSourceSession<'s> {
    /// Takes the session and returns any residual owner.
    fn close(self: Box<Self>) -> ErasedFuture<'s, Finish<'s>>
    where
        Self: 's;
}

/// Close of an erased source session kept in its cell (´[DESIGN-sig:operation:erased-adapters]´).
pub trait ErasedSourceRetainedClose<'s>: ErasedSourceSession<'s> {
    /// Leaves the session in its cell on either outcome.
    fn close_retained(&mut self) -> ErasedFuture<'_, Result<ErasedEvidence, Failure<'s>>>;
}

impl<'s> ErasedOpenSource<'s> {
    /// Closes through the cell that keeps the open session (´[DESIGN-sig:operation:erased-adapters]´).
    /// A failure is inside an outcome. The question mark cannot forward it directly.
    pub fn close(cell: &mut Option<Self>) -> ErasedFuture<'_, SessionEnd<Residual<'s>, ErasedEvidence, Failure<'s>>> {
        crate::unwritten(cell)
    }
}

impl<'s> ByteSourceSession for ErasedOpenSource<'s> {
    type Material = ErasedOctets<'s>;
    type Evidence = ErasedEvidence;
    type Continuation = ErasedOctets<'s>;
    type EndScope = ErasedOctets<'s>;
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
    async fn next(
        &mut self,
    ) -> Result<ByteSourceNext<ErasedOctets<'s>, ErasedEvidence, ErasedOctets<'s>, ErasedOctets<'s>>, Self::Failure> {
        crate::unwritten(self)
    }
}

type SendFailure<'s> = Box<dyn ErasedAdapterFailure<'s> + Send + 's>;
type SendResidual<'s> = Box<dyn ErasedResidual + Send + 's>;
type SendStart<'s> = Result<
    SendErasedOpenSource<'s>,
    (
        SendFailure<'s>,
        Returned<Box<dyn SendErasedSource<'s> + 's>, SendErasedOpenSource<'s>>,
    ),
>;
type SendFinish<'s> = Result<Closed<SendResidual<'s>, ErasedEvidence>, (SendFailure<'s>, Option<SendResidual<'s>>)>;

/// Sendable source session with its selected close, if any (´[DESIGN-sig:operation:erased-adapters]´).
pub type SendErasedOpenSource<'s> = OpenSession<
    dyn SendErasedSourceConsumeClose<'s> + 's,
    dyn SendErasedSourceRetainedClose<'s> + 's,
    dyn SendErasedSourceSession<'s> + 's,
>;

/// Sendable source with hidden owner (´[DESIGN-sig:operation:erased-adapters]´).
pub trait SendErasedSource<'s>: Send {
    /// Lends the scope beyond begin.
    fn scope(&self) -> &'s (dyn Display + Sync + 's);

    /// Consumes the unopened owner and reports custody on failure.
    fn begin<'a>(self: Box<Self>, selection: ErasedSourceSelection<'a>) -> SendErasedFuture<'a, SendStart<'s>>
    where
        's: 'a,
        Self: 'a;
}

/// Sendable session of an erased source (´[DESIGN-sig:operation:erased-adapters]´).
pub trait SendErasedSourceSession<'s>: Send {
    /// Lends the phase.
    fn phase(&self) -> &(dyn Display + 's);
    /// Lends progress.
    fn progress(&self) -> &(dyn Display + 's);

    /// Borrows the session for its next return.
    fn next<'a>(
        &'a mut self,
    ) -> SendErasedFuture<
        'a,
        Result<ByteSourceNext<SendErasedOctets<'s>, ErasedEvidence, SendErasedOctets<'s>, SendErasedOctets<'s>>, SendFailure<'s>>,
    >;
}

/// Sendable consuming close of an erased source session (´[DESIGN-sig:operation:erased-adapters]´).
pub trait SendErasedSourceConsumeClose<'s>: SendErasedSourceSession<'s> {
    /// Takes the session and returns any residual owner.
    fn close(self: Box<Self>) -> SendErasedFuture<'s, SendFinish<'s>>
    where
        Self: 's;
}

/// Sendable close of an erased source session kept in its cell (´[DESIGN-sig:operation:erased-adapters]´).
pub trait SendErasedSourceRetainedClose<'s>: SendErasedSourceSession<'s> {
    /// Leaves the session in its cell on either outcome.
    fn close_retained(&mut self) -> SendErasedFuture<'_, Result<ErasedEvidence, SendFailure<'s>>>;
}

impl<'s> SendErasedOpenSource<'s> {
    /// Closes through the cell that keeps the open session (´[DESIGN-sig:operation:erased-adapters]´).
    /// A failure is inside an outcome. The question mark cannot forward it directly.
    ///
    /// ```
    /// use pn_adapters::SendErasedOpenSource;
    /// fn require_send<T: Send>(_: T) {}
    /// fn end(cell: &mut Option<SendErasedOpenSource<'_>>) {
    ///     require_send(SendErasedOpenSource::close(cell));
    /// }
    /// ```
    pub fn close(cell: &mut Option<Self>) -> SendErasedFuture<'_, SessionEnd<SendResidual<'s>, ErasedEvidence, SendFailure<'s>>> {
        crate::unwritten(cell)
    }
}

impl<'s> SendByteSourceSession for SendErasedOpenSource<'s> {
    type Material = SendErasedOctets<'s>;
    type Evidence = ErasedEvidence;
    type Continuation = SendErasedOctets<'s>;
    type EndScope = SendErasedOctets<'s>;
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
    async fn next(
        &mut self,
    ) -> Result<ByteSourceNext<SendErasedOctets<'s>, ErasedEvidence, SendErasedOctets<'s>, SendErasedOctets<'s>>, Self::Failure>
    {
        crate::unwritten(self)
    }
}

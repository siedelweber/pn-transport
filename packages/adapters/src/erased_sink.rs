//! Hidden sink owners and their sessions (´[DESIGN-sig:operation:erased-adapters]´).

use crate::{
    Closed, ErasedAdapterFailure, ErasedFuture, ErasedResidual, OfferedBytes, OpenSession, Returned, SendErasedFuture,
    SendSinkSession, SessionBinding, SessionEnd, SinkSession, SinkState,
};
use pn_operation_account::Natural;

type Failure<'s> = Box<dyn ErasedAdapterFailure<'s> + 's>;
type Residual<'s> = Box<dyn ErasedResidual + 's>;
type Start<'s> = Result<ErasedOpenSink<'s>, (Failure<'s>, Returned<Box<dyn ErasedSink<'s> + 's>, ErasedOpenSink<'s>>)>;
type Finish<'s> = Result<Closed<Residual<'s>, ()>, (Failure<'s>, Option<Residual<'s>>)>;

/// Local sink session with its selected close, if any (´[DESIGN-sig:operation:erased-adapters]´).
pub type ErasedOpenSink<'s> =
    OpenSession<dyn ErasedSinkConsumeClose<'s> + 's, dyn ErasedSinkRetainedClose<'s> + 's, dyn ErasedSinkSession<'s> + 's>;

/// Local sink with hidden owner (´[DESIGN-sig:operation:erased-adapters]´).
///
/// An append needs the session acquired at begin (´[DESIGN-verif:operation:witnesses-adapter-shapes]´).
///
/// ```
/// use pn_adapters::{ErasedSink, ErasedSinkSession, OpenSession, OfferedBytes};
/// async fn append<'s>(sink: Box<dyn ErasedSink<'s> + 's>, bytes: OfferedBytes<'_>) {
///     if let Ok(OpenSession::Release(mut session)) = sink.begin().await {
///         let _result = session.append(bytes).await;
///     }
/// }
/// ```
///
/// ```compile_fail,E0599
/// use pn_adapters::{ErasedSink, ErasedSinkSession, OpenSession, OfferedBytes};
/// async fn append<'s>(sink: Box<dyn ErasedSink<'s> + 's>, bytes: OfferedBytes<'_>) {
///     let _result = sink.append(bytes).await;
/// }
/// ```
///
/// Each begin takes its own owner (´[DESIGN-verif:operation:witnesses-adapter-shapes]´).
///
/// ```
/// use pn_adapters::ErasedSink;
/// async fn begin<'s>(first: Box<dyn ErasedSink<'s> + 's>, second: Box<dyn ErasedSink<'s> + 's>) {
///     let _a = first.begin().await;
///     let _b = second.begin().await;
/// }
/// ```
///
/// ```compile_fail,E0382
/// use pn_adapters::ErasedSink;
/// async fn begin<'s>(first: Box<dyn ErasedSink<'s> + 's>, second: Box<dyn ErasedSink<'s> + 's>) {
///     let _a = first.begin().await;
///     let _b = first.begin().await;
/// }
/// ```
pub trait ErasedSink<'s> {
    /// Consumes the unopened owner and reports custody on failure.
    fn begin(self: Box<Self>) -> ErasedFuture<'s, Start<'s>>
    where
        Self: 's;
}

/// Local session of an erased sink (´[DESIGN-sig:operation:erased-adapters]´).
pub trait ErasedSinkSession<'s> {
    /// Reports the accepted prefix.
    fn accepted_prefix(&self) -> Natural;
    /// Reports the session state.
    fn state(&self) -> SinkState;
    /// Reports the binding, absent by default.
    fn binding(&self) -> Option<SessionBinding> {
        None
    }

    /// Appends offered octets.
    fn append<'a>(&'a mut self, bytes: OfferedBytes<'a>) -> ErasedFuture<'a, Result<Natural, Failure<'s>>>;
    /// Flushes accepted material.
    fn flush<'a>(&'a mut self) -> ErasedFuture<'a, Result<(), Failure<'s>>>;
    /// Finishes this delivery.
    fn finish<'a>(&'a mut self) -> ErasedFuture<'a, Result<(), Failure<'s>>>;
}

/// Consuming close of an erased sink session (´[DESIGN-sig:operation:erased-adapters]´).
///
/// A value close requires its closing interface (´[DESIGN-verif:operation:witnesses-adapter-shapes]´).
///
/// ```
/// use pn_adapters::{ErasedSinkConsumeClose, ErasedSinkSession};
/// async fn end<'s>(owner: Box<dyn ErasedSinkConsumeClose<'s> + 's>) {
///     let _result = owner.close().await;
/// }
/// ```
///
/// ```compile_fail,E0599
/// use pn_adapters::{ErasedSinkConsumeClose, ErasedSinkSession};
/// async fn end<'s>(owner: Box<dyn ErasedSinkSession<'s> + 's>) {
///     let _result = owner.close().await;
/// }
/// ```
pub trait ErasedSinkConsumeClose<'s>: ErasedSinkSession<'s> {
    /// Takes the session and returns any residual owner.
    fn close(self: Box<Self>) -> ErasedFuture<'s, Finish<'s>>
    where
        Self: 's;
}

/// Close of an erased sink session kept in its cell (´[DESIGN-sig:operation:erased-adapters]´).
pub trait ErasedSinkRetainedClose<'s>: ErasedSinkSession<'s> {
    /// Leaves the session in its cell on either outcome.
    fn close_retained(&mut self) -> ErasedFuture<'_, Result<(), Failure<'s>>>;
}

impl<'s> ErasedOpenSink<'s> {
    /// Closes through the cell that keeps the open session (´[DESIGN-sig:operation:erased-adapters]´).
    /// A failure is inside an outcome. The question mark cannot forward it directly.
    ///
    /// ```
    /// use pn_adapters::ErasedOpenSink;
    /// fn end(cell: &mut Option<ErasedOpenSink<'_>>) {
    ///     let _call = ErasedOpenSink::close(cell);
    /// }
    /// ```
    ///
    /// ```compile_fail,E0599
    /// use pn_adapters::OpenSession;
    /// fn end(cell: &mut Option<OpenSession<(), (), ()>>) {
    ///     let _call = OpenSession::<(), (), ()>::close(cell);
    /// }
    /// ```
    pub fn close(cell: &mut Option<Self>) -> ErasedFuture<'_, SessionEnd<Residual<'s>, (), Failure<'s>>> {
        crate::unwritten(cell)
    }
}

impl<'s> SinkSession for ErasedOpenSink<'s> {
    type Failure = Failure<'s>;

    fn accepted_prefix(&self) -> Natural {
        crate::unwritten(self)
    }

    fn state(&self) -> SinkState {
        crate::unwritten(self)
    }

    fn binding(&self) -> Option<SessionBinding> {
        crate::unwritten(self)
    }

    // Justified: The local session may retain a non-Send author across the call.
    #[expect(clippy::future_not_send, reason = "Local sessions admit non-Send owners")]
    // Justified: The native call is asynchronous and its forwarding body is still unwritten.
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The session signature awaits its forwarding body"
    )]
    async fn append(&mut self, bytes: OfferedBytes<'_>) -> Result<Natural, Self::Failure> {
        crate::unwritten((self, bytes))
    }

    // Justified: The local session may retain a non-Send author across the call.
    #[expect(clippy::future_not_send, reason = "Local sessions admit non-Send owners")]
    // Justified: The native call is asynchronous and its forwarding body is still unwritten.
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The session signature awaits its forwarding body"
    )]
    async fn flush(&mut self) -> Result<(), Self::Failure> {
        crate::unwritten(self)
    }

    // Justified: The local session may retain a non-Send author across the call.
    #[expect(clippy::future_not_send, reason = "Local sessions admit non-Send owners")]
    // Justified: The native call is asynchronous and its forwarding body is still unwritten.
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The session signature awaits its forwarding body"
    )]
    async fn finish(&mut self) -> Result<(), Self::Failure> {
        crate::unwritten(self)
    }
}

type SendFailure<'s> = Box<dyn ErasedAdapterFailure<'s> + Send + 's>;
type SendResidual<'s> = Box<dyn ErasedResidual + Send + 's>;
type SendStart<'s> = Result<
    SendErasedOpenSink<'s>,
    (
        SendFailure<'s>,
        Returned<Box<dyn SendErasedSink<'s> + 's>, SendErasedOpenSink<'s>>,
    ),
>;
type SendFinish<'s> = Result<Closed<SendResidual<'s>, ()>, (SendFailure<'s>, Option<SendResidual<'s>>)>;

/// Sendable sink session with its selected close, if any (´[DESIGN-sig:operation:erased-adapters]´).
pub type SendErasedOpenSink<'s> = OpenSession<
    dyn SendErasedSinkConsumeClose<'s> + 's,
    dyn SendErasedSinkRetainedClose<'s> + 's,
    dyn SendErasedSinkSession<'s> + 's,
>;

/// Sendable sink with hidden owner (´[DESIGN-sig:operation:erased-adapters]´).
///
/// The future itself can travel (´[DESIGN-verif:operation:witnesses-adapter-shapes]´).
///
/// ```
/// use pn_adapters::SendErasedSink;
/// fn travels<T: Send>(_: T) {}
/// fn check<'s>(sink: Box<dyn SendErasedSink<'s> + 's>) {
///     travels(sink.begin());
/// }
/// ```
///
/// ```compile_fail,E0277
/// use pn_adapters::ErasedSink;
/// fn travels<T: Send>(_: T) {}
/// fn check<'s>(sink: Box<dyn ErasedSink<'s> + 's>) {
///     travels(sink.begin());
/// }
/// ```
pub trait SendErasedSink<'s>: Send {
    /// Consumes the unopened owner and reports custody on failure.
    fn begin(self: Box<Self>) -> SendErasedFuture<'s, SendStart<'s>>
    where
        Self: 's;
}

/// Sendable session of an erased sink (´[DESIGN-sig:operation:erased-adapters]´).
pub trait SendErasedSinkSession<'s>: Send {
    /// Reports the accepted prefix.
    fn accepted_prefix(&self) -> Natural;
    /// Reports the session state.
    fn state(&self) -> SinkState;
    /// Reports the binding, absent by default.
    fn binding(&self) -> Option<SessionBinding> {
        None
    }

    /// Appends offered octets.
    fn append<'a>(&'a mut self, bytes: OfferedBytes<'a>) -> SendErasedFuture<'a, Result<Natural, SendFailure<'s>>>;
    /// Flushes accepted material.
    fn flush<'a>(&'a mut self) -> SendErasedFuture<'a, Result<(), SendFailure<'s>>>;
    /// Finishes this delivery.
    fn finish<'a>(&'a mut self) -> SendErasedFuture<'a, Result<(), SendFailure<'s>>>;
}

/// Sendable consuming close of an erased sink session (´[DESIGN-sig:operation:erased-adapters]´).
pub trait SendErasedSinkConsumeClose<'s>: SendErasedSinkSession<'s> {
    /// Takes the session and returns any residual owner.
    fn close(self: Box<Self>) -> SendErasedFuture<'s, SendFinish<'s>>
    where
        Self: 's;
}

/// Sendable close of an erased sink session kept in its cell (´[DESIGN-sig:operation:erased-adapters]´).
pub trait SendErasedSinkRetainedClose<'s>: SendErasedSinkSession<'s> {
    /// Leaves the session in its cell on either outcome.
    fn close_retained(&mut self) -> SendErasedFuture<'_, Result<(), SendFailure<'s>>>;
}

impl<'s> SendErasedOpenSink<'s> {
    /// Closes through the cell that keeps the open session (´[DESIGN-sig:operation:erased-adapters]´).
    /// A failure is inside an outcome. The question mark cannot forward it directly.
    ///
    /// ```
    /// use pn_adapters::SendErasedOpenSink;
    /// fn require_send<T: Send>(_: T) {}
    /// fn end(cell: &mut Option<SendErasedOpenSink<'_>>) {
    ///     require_send(SendErasedOpenSink::close(cell));
    /// }
    /// ```
    ///
    /// ```compile_fail,E0277
    /// use pn_adapters::ErasedOpenSink;
    /// fn require_send<T: Send>(_: T) {}
    /// fn end(cell: &mut Option<ErasedOpenSink<'_>>) {
    ///     require_send(ErasedOpenSink::close(cell));
    /// }
    /// ```
    pub fn close(cell: &mut Option<Self>) -> SendErasedFuture<'_, SessionEnd<SendResidual<'s>, (), SendFailure<'s>>> {
        crate::unwritten(cell)
    }
}

impl<'s> SendSinkSession for SendErasedOpenSink<'s> {
    type Failure = SendFailure<'s>;

    fn accepted_prefix(&self) -> Natural {
        crate::unwritten(self)
    }

    fn state(&self) -> SinkState {
        crate::unwritten(self)
    }

    fn binding(&self) -> Option<SessionBinding> {
        crate::unwritten(self)
    }

    // Justified: The native call is asynchronous and its forwarding body is still unwritten.
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The session signature awaits its forwarding body"
    )]
    async fn append(&mut self, bytes: OfferedBytes<'_>) -> Result<Natural, Self::Failure> {
        crate::unwritten((self, bytes))
    }

    // Justified: The native call is asynchronous and its forwarding body is still unwritten.
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The session signature awaits its forwarding body"
    )]
    async fn flush(&mut self) -> Result<(), Self::Failure> {
        crate::unwritten(self)
    }

    // Justified: The native call is asynchronous and its forwarding body is still unwritten.
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The session signature awaits its forwarding body"
    )]
    async fn finish(&mut self) -> Result<(), Self::Failure> {
        crate::unwritten(self)
    }
}

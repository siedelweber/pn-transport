//! Delivery to a new or lent session (´[DESIGN-sig:operation:native-sink]´).

use std::sync::Arc;

use pn_operation_account::Natural;

use crate::{CallFailure, ConsumerAdapter, Returned, SelectedClose, SendSelectedClose};

/// Phase of a sink session. An unfamiliar state precludes entry (´[DESIGN-sig:operation:native-sink]´).
///
/// `SinkState` requires a default outside the package.
///
/// ```
/// use pn_adapters::SinkState;
/// fn classify(value: SinkState) -> u8 {
///     match value {
///         SinkState::Ready => 0,
///         SinkState::Entered => 1,
///         SinkState::Ended => 2,
///         SinkState::Failed => 3,
///         _ => 99,
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_adapters::SinkState;
/// fn classify(value: SinkState) -> u8 {
///     match value {
///         SinkState::Ready => 0,
///         SinkState::Entered => 1,
///         SinkState::Ended => 2,
///         SinkState::Failed => 3,
///     }
/// }
/// ```
#[non_exhaustive]
#[derive(Debug, PartialEq, Eq)]
pub enum SinkState {
    /// Reconciled and ready.
    Ready,
    /// An earlier call still needs reconciliation.
    Entered,
    /// The session ended.
    Ended,
    /// The session failed.
    Failed,
}

/// Phase of the host's close (´[DESIGN-sig:operation:native-sink]´).
///
/// `CloseAuthority` divides all cases.
///
/// ```
/// use pn_adapters::CloseAuthority;
/// fn classify(value: CloseAuthority) -> u8 {
///     match value {
///         CloseAuthority::Unentered => 0,
///         CloseAuthority::Entered => 1,
///         CloseAuthority::Ended => 2,
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseAuthority {
    /// Close has yet to start.
    Unentered,
    /// Close is underway.
    Entered,
    /// Close has ended.
    Ended,
}

/// Content, permissions and closing authority of an open sink session (´[DESIGN-sig:operation:native-sink]´).
#[derive(Debug)]
pub struct SessionBinding {
    /// Content and range for which the session is open.
    pub content: [u8; 32],
    /// Host owner retaining the session.
    pub closing_owner: [u8; 32],
    /// Permission to append.
    pub append: bool,
    /// Permission to flush.
    pub flush: bool,
    /// Permission to finish.
    pub finish: bool,
    /// Present for a real duty alone.
    pub closing: Option<CloseAuthority>,
}

/// Shared backing independent of the call (´[DESIGN-sig:operation:native-sink]´).
pub struct RetainedBytes(pub(super) Arc<[u8]>);

impl core::fmt::Debug for RetainedBytes {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::unwritten((self, formatter))
    }
}

impl AsRef<[u8]> for RetainedBytes {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

/// Octets offered for an append or lent as a whole wire request (´[DESIGN-sig:operation:native-sink]´).
/// (´[DESIGN-sig:operation:native-wire]´).
pub struct OfferedBytes<'b> {
    bytes: &'b [u8],
    // Justified: The unit test reads the backing before the retention body is written.
    #[cfg_attr(not(test), expect(dead_code, reason = "The reader awaits its body"))]
    pub(super) backing: Option<&'b RetainedBytes>,
}

impl core::fmt::Debug for OfferedBytes<'_> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::unwritten((self, formatter))
    }
}

impl AsRef<[u8]> for OfferedBytes<'_> {
    fn as_ref(&self) -> &[u8] {
        self.bytes
    }
}

impl<'b> OfferedBytes<'b> {
    pub(super) fn retained(backing: &'b RetainedBytes) -> Self {
        Self {
            bytes: backing.as_ref(),
            backing: Some(backing),
        }
    }

    /// Shares the backing except for an explicitly borrowed delivery.
    #[must_use]
    pub fn retain(&self) -> Option<RetainedBytes> {
        crate::unwritten(self)
    }
}

/// Exclusive loan of a host session (´[DESIGN-sig:operation:source-wire-custody]´).
///
/// The host keeps closing authority. Delivery checks the stated content and owner
/// against the session (´[DESIGN-sig:operation:native-sink]´).
#[must_use]
pub struct SinkLoan<'a, S: ?Sized> {
    // Justified: The storage call is built and its unit test reads this field.
    #[cfg_attr(not(test), expect(dead_code, reason = "Built calls store it and unit tests read it"))]
    session: &'a mut S,
    binding: Option<([u8; 32], [u8; 32])>,
    prefix: Option<Natural>,
    adapter: Option<ConsumerAdapter>,
    external: bool,
}

impl<S: ?Sized> core::fmt::Debug for SinkLoan<'_, S> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::unwritten((self, formatter))
    }
}

impl<S: ?Sized> SinkLoan<'_, S> {
    /// States the content and closing owner together. A later call replaces both (´[DESIGN-def:operation:host-roles]´).
    /// Without both designations delivery enters no session call (´[DESIGN-sig:operation:native-sink]´).
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn bound_to(mut self, content: [u8; 32], closing_owner: [u8; 32]) -> Self {
        self.binding = Some((content, closing_owner));
        self
    }

    /// States the expected accepted prefix. A later call replaces it (´[DESIGN-def:operation:host-roles]´).
    /// If omitted, the prefix is the one the session shows (´[DESIGN-sig:operation:native-sink]´).
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn at_prefix(mut self, prefix: Natural) -> Self {
        self.prefix = Some(prefix);
        self
    }

    /// Records the host declaration in place of any earlier contract (´[DESIGN-def:operation:host-roles]´).
    /// An ordinary sink without a contract uses the published default
    /// (´[DESIGN-dec:execution:question-adapter-default]´).
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn contract(mut self, adapter: ConsumerAdapter) -> Self {
        self.adapter = Some(adapter);
        self
    }

    /// Declares possible use beyond completion or drop. Omission promises release by then (´[DESIGN-def:operation:host-roles]´).
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn external_loan(mut self) -> Self {
        self.external = true;
        self
    }
}

/// Begins one sink session (´[DESIGN-sig:operation:native-sink]´).
///
/// The examples for `SelectedClose` and `SendSelectedClose` implement the two sink forms.
///
/// An unopened sink begins once (´[DESIGN-verif:operation:witnesses-adapter-shapes]´).
/// An append belongs to the acquired session.
///
/// ```
/// use pn_adapters::{Sink, SinkSession, OfferedBytes};
/// async fn first<S: Sink>(sink: S, bytes: OfferedBytes<'_>) {
///     if let Ok(mut session) = sink.begin().await {
///         let _result = session.append(bytes).await;
///     }
/// }
/// ```
///
/// ```compile_fail,E0599
/// use pn_adapters::{Sink, SinkSession, OfferedBytes};
/// async fn early<S: Sink>(mut sink: S, bytes: OfferedBytes<'_>) {
///     let _result = sink.append(bytes).await;
/// }
/// ```
///
/// ```compile_fail,E0382
/// use pn_adapters::Sink;
/// async fn repeated<S: Sink>(sink: S) {
///     let _first = sink.begin().await;
///     let _second = sink.begin().await;
/// }
/// ```
///
/// Native calls use static dispatch (´[DESIGN-verif:operation:witnesses-adapter-shapes]´).
///
/// ```
/// use pn_adapters::Sink;
/// fn accepts<S: Sink>(_: &S) {}
/// ```
///
/// ```compile_fail,E0038
/// use pn_adapters::Sink;
/// fn object(_: &dyn Sink) {}
/// ```
///
/// A future can travel under the sendable contract (´[DESIGN-verif:operation:witnesses-adapter-shapes]´).
///
/// ```
/// use pn_adapters::SendSink;
/// fn transfer<T: Send>(_: T) {}
/// fn send<S: SendSink>(sink: S) { transfer(sink.begin()); }
/// ```
///
/// ```compile_fail,E0277
/// use pn_adapters::Sink;
/// fn transfer<T: Send>(_: T) {}
/// fn send<S: Sink + Send>(sink: S) { transfer(sink.begin()); }
/// ```
///
/// A Send interface alone does not satisfy a local bound (´[DESIGN-verif:operation:witnesses-adapter-shapes]´).
///
/// ```
/// use pn_adapters::Sink;
/// fn local<S: Sink>(_: S) {}
/// fn use_local<S: Sink>(sink: S) { local(sink); }
/// ```
///
/// ```compile_fail,E0277
/// use pn_adapters::{Sink, SendSink};
/// fn local<S: Sink>(_: S) {}
/// fn direct<S: SendSink>(sink: S) { local(sink); }
/// ```
// Justified: The native signature gives ordinary async methods and has a separate Send interface.
#[expect(async_fn_in_trait, reason = "The native signature has a separate Send twin")]
pub trait Sink: Sized {
    /// Session acquired on success.
    type Session: SinkSession<Failure = Self::Failure>;
    /// One failure for begin, the session and close.
    type Failure: CallFailure;
    /// Close selected for this session.
    type Closing: SelectedClose<Self::Session, Self::Failure, Settlement = ()>;

    /// Transfers the unopened adapter into the call.
    ///
    /// # Errors
    /// Gives the failure beside the owner actually returned.
    async fn begin(self) -> Result<Self::Session, (Self::Failure, Returned<Self, Self::Session>)>;
}

/// Send form of Sink. Begins one sink session (´[DESIGN-sig:operation:native-sink]´).
/// (´[DESIGN-sig:operation:adapter-shape]´).
/// (´[DESIGN-sig:operation:erased-adapters]´).
pub trait SendSink: Sized + Send {
    /// Session acquired on success.
    type Session: SendSinkSession<Failure = Self::Failure>;
    /// One failure for begin, the session and close.
    type Failure: CallFailure + Send;
    /// Close selected for this session.
    type Closing: SendSelectedClose<Self::Session, Self::Failure, Settlement = ()>;

    /// Transfers the unopened adapter into the call.
    ///
    /// # Errors
    /// Gives the failure beside the owner actually returned.
    fn begin(self) -> impl Future<Output = crate::Begin<Self, Self::Session, Self::Failure>> + Send;
}

/// Records each accepted increment before suspension or failure (´[DESIGN-dec:operation:accepted-prefix]´) (´[DESIGN-sig:operation:native-sink]´).
///
/// A consuming close requires the corresponding session interface (´[DESIGN-verif:operation:witnesses-adapter-shapes]´).
///
/// ```
/// use pn_adapters::{SinkSession, SessionConsumeClose};
/// async fn offered<S: SinkSession + SessionConsumeClose>(session: S) {
///     let _result = session.close().await;
/// }
/// ```
///
/// ```compile_fail,E0599
/// use pn_adapters::{SinkSession, SessionConsumeClose};
/// async fn absent<S: SinkSession>(session: S) {
///     let _result = session.close().await;
/// }
/// ```
///
/// A loan excludes another until its final use. The host waits for safe release in a declared
/// reusable state before lending again (´[DESIGN-sig:operation:source-wire-custody]´).
///
/// ```
/// use pn_adapters::SinkSession;
/// fn successive<S: SinkSession>(session: &mut S) {
///     let _unused = session.loan();
///     // No delivery used the first loan, so there is nothing to await.
///     let _second = session.loan();
/// }
/// ```
///
/// ```compile_fail,E0499
/// use pn_adapters::SinkSession;
/// fn overlapping<S: SinkSession>(session: &mut S) {
///     let first = session.loan();
///     let _second = session.loan();
///     let _declared = first.external_loan();
/// }
/// ```
// Justified: The native signature gives ordinary async methods and has a separate Send interface.
#[expect(async_fn_in_trait, reason = "The native signature has a separate Send twin")]
pub trait SinkSession {
    /// One failure type for the session.
    type Failure: CallFailure;

    /// Reports the committed increment.
    ///
    /// # Errors
    /// The accepted prefix still records committed octets on failure.
    async fn append(&mut self, bytes: OfferedBytes<'_>) -> Result<Natural, Self::Failure>;

    /// Flushes the active session without adding payload.
    ///
    /// # Errors
    /// A failed flush leaves the session with its lender.
    async fn flush(&mut self) -> Result<(), Self::Failure>;

    /// Finishes delivery.
    ///
    /// # Errors
    /// A failed finish leaves the session with its lender.
    async fn finish(&mut self) -> Result<(), Self::Failure>;

    /// Gives the committed total across the session.
    fn accepted_prefix(&self) -> Natural;
    /// Observes the current state.
    fn state(&self) -> SinkState;

    /// Shows content, permissions and closing authority. The default gives none.
    fn binding(&self) -> Option<SessionBinding> {
        None
    }

    /// Lends the session exclusively for one delivery (´[DESIGN-sig:operation:source-wire-custody]´).
    /// Even after the borrow ends, the host waits for safe release in a declared reusable state
    /// before lending again (´[DESIGN-sig:operation:source-wire-custody]´)
    /// (´[DESIGN-rule:operation:custody-external-success]´).
    fn loan(&mut self) -> SinkLoan<'_, Self> {
        SinkLoan {
            session: self,
            binding: None,
            prefix: None,
            adapter: None,
            external: false,
        }
    }
}

/// Send form of `SinkSession` (´[DESIGN-sig:operation:erased-adapters]´).
///
/// Records each accepted increment before suspension or failure (´[DESIGN-dec:operation:accepted-prefix]´) (´[DESIGN-sig:operation:native-sink]´).
pub trait SendSinkSession: Send {
    /// One failure type for the session.
    type Failure: CallFailure + Send;

    /// Reports the committed increment.
    ///
    /// # Errors
    /// The accepted prefix still records committed octets on failure.
    fn append(&mut self, bytes: OfferedBytes<'_>) -> impl Future<Output = Result<Natural, Self::Failure>> + Send;

    /// Flushes the active session without adding payload.
    ///
    /// # Errors
    /// A failed flush leaves the session with its lender.
    fn flush(&mut self) -> impl Future<Output = Result<(), Self::Failure>> + Send;

    /// Finishes delivery.
    ///
    /// # Errors
    /// A failed finish leaves the session with its lender.
    fn finish(&mut self) -> impl Future<Output = Result<(), Self::Failure>> + Send;

    /// Gives the committed total across the session.
    fn accepted_prefix(&self) -> Natural;
    /// Observes the current state.
    fn state(&self) -> SinkState;

    /// Shows content, permissions and closing authority. The default gives none.
    fn binding(&self) -> Option<SessionBinding> {
        None
    }
}

/// Settles external loans together while the host keeps the session open (´[DESIGN-sig:operation:adapter-shape]´).
// Justified: The native signature gives ordinary async methods and has a separate Send interface.
#[expect(async_fn_in_trait, reason = "The native signature has a separate Send twin")]
pub trait LoanSettlement {
    /// Failure of settlement.
    type Failure: CallFailure;

    /// Reports completion after the release of every external loan.
    ///
    /// # Errors
    /// Returns the failure with the owner still in its cell.
    async fn settle_loans(&mut self) -> Result<(), Self::Failure>;
}

/// Send form of `LoanSettlement`. Settles external loans together while the host keeps the session open (´[DESIGN-sig:operation:adapter-shape]´).
pub trait SendLoanSettlement: Send {
    /// Failure of settlement.
    type Failure: CallFailure + Send;

    /// Reports completion after the release of every external loan.
    ///
    /// # Errors
    /// Returns the failure with the owner still in its cell.
    fn settle_loans(&mut self) -> impl Future<Output = Result<(), Self::Failure>> + Send;
}

#[cfg(test)]
mod tests {
    //! Lending and storage only (´[DESIGN-sig:operation:native-sink]´).

    use super::{ConsumerAdapter, Natural, OfferedBytes, RetainedBytes, SendSinkSession, SinkSession, SinkState};
    use crate::CallFailure;
    use std::sync::Arc;

    struct Session;

    impl CallFailure for Session {
        type Phase = ();
        type Subject = ();
        type Detail = ();

        fn phase(&self) -> &() {
            &()
        }
        fn subject(&self) -> &() {
            &()
        }
        fn detail(&self) -> &() {
            &()
        }
    }

    impl SinkSession for Session {
        type Failure = Self;

        fn append(&mut self, _: OfferedBytes<'_>) -> impl Future<Output = Result<Natural, Self>> {
            core::future::ready(Err(Self))
        }
        fn flush(&mut self) -> impl Future<Output = Result<(), Self>> {
            core::future::ready(Err(Self))
        }
        fn finish(&mut self) -> impl Future<Output = Result<(), Self>> {
            core::future::ready(Err(Self))
        }
        fn accepted_prefix(&self) -> Natural {
            Natural::from(0_u64)
        }
        fn state(&self) -> SinkState {
            SinkState::Ready
        }
    }

    impl SendSinkSession for Session {
        type Failure = Self;

        fn append(&mut self, _: OfferedBytes<'_>) -> impl Future<Output = Result<Natural, Self>> + Send {
            core::future::ready(Err(Self))
        }
        fn flush(&mut self) -> impl Future<Output = Result<(), Self>> + Send {
            core::future::ready(Err(Self))
        }
        fn finish(&mut self) -> impl Future<Output = Result<(), Self>> + Send {
            core::future::ready(Err(Self))
        }
        fn accepted_prefix(&self) -> Natural {
            Natural::from(0_u64)
        }
        fn state(&self) -> SinkState {
            SinkState::Ready
        }
    }

    /// Absence of optional observations at the supplied defaults.
    /// ´test:unit:session-defaults-lend-nothing´
    #[test]
    fn session_defaults_lend_nothing() {
        assert!(SinkSession::binding(&Session).is_none());
        assert!(SendSinkSession::binding(&Session).is_none());
        assert_eq!(Session.reached(), None);
    }

    /// Stating a loan keeps its exclusive target and the latest operands.
    /// ´test:unit:loan-declarations-preserve-neighbours´
    #[test]
    fn loan_declarations_preserve_neighbours() {
        let mut session = Session;
        let target = core::ptr::from_mut(&mut session);
        let loan = SinkSession::loan(&mut session);
        assert!(loan.binding.is_none());
        assert!(loan.prefix.is_none());
        assert!(loan.adapter.is_none());
        assert!(!loan.external);

        let first = loan
            .bound_to([1; 32], [2; 32])
            .at_prefix(Natural::from(0_u64))
            .contract(ConsumerAdapter::default())
            .external_loan();
        assert_eq!(first.binding, Some(([1; 32], [2; 32])));
        assert_eq!(first.prefix, Some(Natural::from(0_u64)));
        assert!(first.external);
        assert!(first.adapter.as_ref().is_some_and(|adapter| !adapter.declares_serial()));

        let rebound = first.bound_to([3; 32], [4; 32]);
        assert!(rebound.external);
        assert_eq!(rebound.prefix, Some(Natural::from(0_u64)));
        assert!(rebound.adapter.as_ref().is_some_and(|adapter| !adapter.declares_serial()));
        let rebound = rebound.at_prefix(Natural::from(9_u64));
        assert_eq!(rebound.binding, Some(([3; 32], [4; 32])));
        assert!(rebound.adapter.as_ref().is_some_and(|adapter| !adapter.declares_serial()));
        assert!(rebound.external);
        let last = rebound.contract(ConsumerAdapter::default().serial());
        assert_eq!(last.binding, Some(([3; 32], [4; 32])));
        assert_eq!(last.prefix, Some(Natural::from(9_u64)));
        assert!(last.external);
        assert!(last.adapter.as_ref().is_some_and(ConsumerAdapter::declares_serial));
        assert_eq!(target, core::ptr::from_mut(last.session));
    }

    /// The offered view and the retained backing lend the chosen octets.
    /// ´test:unit:bytes-lend-declared-slice´
    #[test]
    fn bytes_lend_declared_slice() {
        let retained = RetainedBytes(Arc::from(&b"abc"[..]));
        let offered = OfferedBytes {
            bytes: retained.as_ref(),
            backing: Some(&retained),
        };
        assert_eq!(retained.as_ref(), b"abc");
        assert_eq!(offered.as_ref(), b"abc");
        assert!(offered.backing.is_some_and(|owner| core::ptr::eq(owner, &raw const retained)));
        let empty = OfferedBytes {
            bytes: &[],
            backing: None,
        };
        assert_eq!(empty.as_ref(), b"");
        assert!(empty.backing.is_none());
    }
}

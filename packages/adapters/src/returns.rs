//! Ownership at begin and close (´[DESIGN-sig:operation:adapter-returns]´).

/// Observations of a failed call (´[DESIGN-sig:operation:adapter-returns]´).
pub trait CallFailure {
    /// Phase in which the call failed.
    type Phase: ?Sized;
    /// Subject of the failure.
    type Subject: ?Sized;
    /// Further evidence of the failure.
    type Detail: ?Sized;

    /// Lends the phase.
    fn phase(&self) -> &Self::Phase;
    /// Lends the subject.
    fn subject(&self) -> &Self::Subject;
    /// Lends the detail.
    fn detail(&self) -> &Self::Detail;

    /// Lends received octets the failure kept. The default gives none.
    fn reached(&self) -> Option<&[u8]> {
        None
    }
}

/// Custody beside a failed begin (´[DESIGN-sig:operation:adapter-returns]´).
///
/// ```
/// use pn_adapters::Returned;
/// fn classify(value: Returned<(), ()>) -> u8 {
///     match value {
///         Returned::Original(_) => 0,
///         Returned::Session(_) => 1,
///         Returned::Nothing => 2,
///     }
/// }
/// ```
pub enum Returned<O, S> {
    /// The unopened adapter with any loans it carried.
    Original(O),
    /// A partial session with its loans.
    Session(S),
    /// No owner returned.
    Nothing,
}

impl<O, S> core::fmt::Debug for Returned<O, S> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::unwritten((self, formatter))
    }
}

/// What a successful consuming close gives back (´[DESIGN-sig:operation:adapter-returns]´).
pub struct Closed<R, T> {
    /// Session or residual owner, where one remains.
    pub owner: Option<R>,
    /// Report about release.
    pub settlement: T,
}

impl<R, T> core::fmt::Debug for Closed<R, T> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::unwritten((self, formatter))
    }
}

/// Closing that takes ownership of the session (´[DESIGN-sig:operation:adapter-returns]´).
// Justified: The native signature gives ordinary async methods and has a separate Send interface.
#[expect(async_fn_in_trait, reason = "The native signature has a separate Send twin")]
pub trait SessionConsumeClose {
    /// Failure shared by the adapter's calls.
    type Failure: CallFailure;
    /// Owner that can remain after the close.
    type Residual;
    /// Release report that borrows nothing.
    type Settlement: 'static;

    /// Closes once and returns any owner still held.
    ///
    /// # Errors
    /// Gives the failure and the remaining owner, if any.
    async fn close(self) -> Result<Closed<Self::Residual, Self::Settlement>, (Self::Failure, Option<Self::Residual>)>;
}

/// Send form of `SessionConsumeClose`. Closing that takes ownership of the session (´[DESIGN-sig:operation:adapter-returns]´).
/// (´[DESIGN-sig:operation:erased-adapters]´).
pub trait SendSessionConsumeClose: Send {
    /// Failure shared by the adapter's calls.
    type Failure: CallFailure + Send;
    /// Owner that can remain after the close.
    type Residual: Send;
    /// Release report that borrows nothing.
    type Settlement: 'static + Send;

    /// Closes once and returns any owner still held.
    ///
    /// # Errors
    /// Gives the failure and the remaining owner, if any.
    fn close(self) -> impl Future<Output = CloseResult<Self::Residual, Self::Settlement, Self::Failure>> + Send;
}

/// Closing from a cell that keeps the session (´[DESIGN-sig:operation:adapter-returns]´).
// Justified: The native signature gives ordinary async methods and has a separate Send interface.
#[expect(async_fn_in_trait, reason = "The native signature has a separate Send twin")]
pub trait SessionRetainedClose {
    /// Failure shared by the adapter's calls.
    type Failure: CallFailure;
    /// Release report that borrows nothing.
    type Settlement: 'static;

    /// Closes the retained session once.
    ///
    /// # Errors
    /// The cell keeps the session on failure.
    async fn close_retained(&mut self) -> Result<Self::Settlement, Self::Failure>;
}

/// Send form of `SessionRetainedClose`. Closing from a cell that keeps the session (´[DESIGN-sig:operation:adapter-returns]´).
/// (´[DESIGN-sig:operation:erased-adapters]´).
pub trait SendSessionRetainedClose: Send {
    /// Failure shared by the adapter's calls.
    type Failure: CallFailure + Send;
    /// Release report that borrows nothing.
    type Settlement: 'static + Send;

    /// Closes the retained session once.
    ///
    /// # Errors
    /// The cell keeps the session on failure.
    fn close_retained(&mut self) -> impl Future<Output = Result<Self::Settlement, Self::Failure>> + Send;
}

mod private {
    pub trait Sealed {}
}

/// Selects closing by value (´[DESIGN-sig:operation:adapter-returns]´).
///
/// A caller names the selector as a type.
///
/// ```
/// use pn_adapters::AdapterConsumeClose;
/// type Closing = AdapterConsumeClose;
/// ```
///
/// The field is private.
///
/// ```compile_fail,E0423
/// use pn_adapters::AdapterConsumeClose;
/// let closing = AdapterConsumeClose(());
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct AdapterConsumeClose(());

impl private::Sealed for AdapterConsumeClose {}

/// Selects closing from a retained cell (´[DESIGN-sig:operation:adapter-returns]´).
///
/// A caller names the selector as a type.
///
/// ```
/// use pn_adapters::AdapterRetainedClose;
/// type Closing = AdapterRetainedClose;
/// ```
///
/// The field is private.
///
/// ```compile_fail,E0423
/// use pn_adapters::AdapterRetainedClose;
/// let closing = AdapterRetainedClose(());
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct AdapterRetainedClose(());

impl private::Sealed for AdapterRetainedClose {}

/// Selects release without a real closing duty (´[DESIGN-sig:operation:adapter-returns]´).
///
/// A caller names the selector as a type.
///
/// ```
/// use pn_adapters::AdapterRelease;
/// type Closing = AdapterRelease;
/// ```
///
/// The field is private.
///
/// ```compile_fail,E0423
/// use pn_adapters::AdapterRelease;
/// let closing = AdapterRelease(());
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct AdapterRelease(());

impl private::Sealed for AdapterRelease {}

/// The stated closing form of a hidden adapter (´[DESIGN-sig:operation:adapter-returns]´).
///
/// `ClosingForm` requires a default outside the package (´[DESIGN-sig:operation:adapter-binding]´).
///
/// ```
/// use pn_adapters::ClosingForm;
/// fn classify(value: ClosingForm) -> u8 {
///     match value {
///         ClosingForm::ConsumeClose => 0,
///         ClosingForm::RetainedClose => 1,
///         ClosingForm::Release => 2,
///         _ => 99,
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_adapters::ClosingForm;
/// fn classify(value: ClosingForm) -> u8 {
///     match value {
///         ClosingForm::ConsumeClose => 0,
///         ClosingForm::RetainedClose => 1,
///         ClosingForm::Release => 2,
///     }
/// }
/// ```
#[non_exhaustive]
#[derive(Debug, PartialEq, Eq)]
pub enum ClosingForm {
    /// Close by value.
    ConsumeClose,
    /// Close in a retained cell.
    RetainedClose,
    /// Release without a close.
    Release,
}

impl private::Sealed for ClosingForm {}

/// Selects the local close of session S with failure F (´[DESIGN-sig:operation:adapter-returns]´).
///
/// Release needs no closing implementation.
///
/// ```
/// use pn_adapters::{AdapterRelease, AdapterConsumeClose, SelectedClose};
/// fn select<S, F, C: SelectedClose<S, F, Settlement = ()>>() {}
/// fn choose<S, F>() { select::<S, F, AdapterRelease>(); }
/// ```
///
/// ```compile_fail,E0277
/// use pn_adapters::{AdapterRelease, AdapterConsumeClose, SelectedClose};
/// fn select<S, F, C: SelectedClose<S, F, Settlement = ()>>() {}
/// fn choose<S, F>() { select::<S, F, AdapterConsumeClose>(); }
/// ```
///
/// A sink selects a close with the same failure and unit settlement.
///
/// ```
/// use pn_adapters::{AdapterConsumeClose, CallFailure, Closed, OfferedBytes, Returned,
///     SessionConsumeClose, Sink, SinkSession, SinkState};
/// use pn_operation_account::Natural;
///
/// struct Fault<T>(T);
/// impl<T> CallFailure for Fault<T> {
///     type Phase = ();
///     type Subject = ();
///     type Detail = T;
///     fn phase(&self) -> &() { &() }
///     fn subject(&self) -> &() { &() }
///     fn detail(&self) -> &T { &self.0 }
/// }
///
/// struct Page;
/// impl SinkSession for Page {
///     type Failure = Fault<()>;
///     async fn append(&mut self, _: OfferedBytes<'_>) -> Result<Natural, Self::Failure> {
///         Err(Fault(()))
///     }
///     async fn flush(&mut self) -> Result<(), Self::Failure> { Ok(()) }
///     async fn finish(&mut self) -> Result<(), Self::Failure> { Ok(()) }
///     fn accepted_prefix(&self) -> Natural { Natural::from(0_u64) }
///     fn state(&self) -> SinkState { SinkState::Ready }
/// }
///
/// impl SessionConsumeClose for Page {
///     type Failure = Fault<()>;
///     type Residual = ();
///     type Settlement = ();
///     async fn close(self) -> Result<Closed<(), Self::Settlement>, (Self::Failure, Option<()>)> {
///         Ok(Closed { owner: None, settlement: Self::Settlement::default() })
///     }
/// }
///
/// struct Printer;
/// impl Sink for Printer {
///     type Session = Page;
///     type Failure = Fault<()>;
///     type Closing = AdapterConsumeClose;
///     async fn begin(self) -> Result<Page, (Self::Failure, Returned<Self, Page>)> { Ok(Page) }
/// }
/// ```
///
/// A different closing failure breaks the role's bound.
///
/// ```compile_fail,E0271
/// use pn_adapters::{AdapterConsumeClose, CallFailure, Closed, OfferedBytes, Returned,
///     SessionConsumeClose, Sink, SinkSession, SinkState};
/// use pn_operation_account::Natural;
///
/// struct Fault<T>(T);
/// impl<T> CallFailure for Fault<T> {
///     type Phase = ();
///     type Subject = ();
///     type Detail = T;
///     fn phase(&self) -> &() { &() }
///     fn subject(&self) -> &() { &() }
///     fn detail(&self) -> &T { &self.0 }
/// }
///
/// struct Page;
/// impl SinkSession for Page {
///     type Failure = Fault<()>;
///     async fn append(&mut self, _: OfferedBytes<'_>) -> Result<Natural, Self::Failure> {
///         Err(Fault(()))
///     }
///     async fn flush(&mut self) -> Result<(), Self::Failure> { Ok(()) }
///     async fn finish(&mut self) -> Result<(), Self::Failure> { Ok(()) }
///     fn accepted_prefix(&self) -> Natural { Natural::from(0_u64) }
///     fn state(&self) -> SinkState { SinkState::Ready }
/// }
///
/// impl SessionConsumeClose for Page {
///     type Failure = Fault<u8>;
///     type Residual = ();
///     type Settlement = ();
///     async fn close(self) -> Result<Closed<(), Self::Settlement>, (Self::Failure, Option<()>)> {
///         Ok(Closed { owner: None, settlement: Self::Settlement::default() })
///     }
/// }
///
/// struct Printer;
/// impl Sink for Printer {
///     type Session = Page;
///     type Failure = Fault<()>;
///     type Closing = AdapterConsumeClose;
///     async fn begin(self) -> Result<Page, (Self::Failure, Returned<Self, Page>)> { Ok(Page) }
/// }
/// ```
///
/// A non-unit report also breaks that bound.
///
/// ```compile_fail,E0271
/// use pn_adapters::{AdapterConsumeClose, CallFailure, Closed, OfferedBytes, Returned,
///     SessionConsumeClose, Sink, SinkSession, SinkState};
/// use pn_operation_account::Natural;
///
/// struct Fault<T>(T);
/// impl<T> CallFailure for Fault<T> {
///     type Phase = ();
///     type Subject = ();
///     type Detail = T;
///     fn phase(&self) -> &() { &() }
///     fn subject(&self) -> &() { &() }
///     fn detail(&self) -> &T { &self.0 }
/// }
///
/// struct Page;
/// impl SinkSession for Page {
///     type Failure = Fault<()>;
///     async fn append(&mut self, _: OfferedBytes<'_>) -> Result<Natural, Self::Failure> {
///         Err(Fault(()))
///     }
///     async fn flush(&mut self) -> Result<(), Self::Failure> { Ok(()) }
///     async fn finish(&mut self) -> Result<(), Self::Failure> { Ok(()) }
///     fn accepted_prefix(&self) -> Natural { Natural::from(0_u64) }
///     fn state(&self) -> SinkState { SinkState::Ready }
/// }
///
/// impl SessionConsumeClose for Page {
///     type Failure = Fault<()>;
///     type Residual = ();
///     type Settlement = u8;
///     async fn close(self) -> Result<Closed<(), Self::Settlement>, (Self::Failure, Option<()>)> {
///         Ok(Closed { owner: None, settlement: Self::Settlement::default() })
///     }
/// }
///
/// struct Printer;
/// impl Sink for Printer {
///     type Session = Page;
///     type Failure = Fault<()>;
///     type Closing = AdapterConsumeClose;
///     async fn begin(self) -> Result<Page, (Self::Failure, Returned<Self, Page>)> { Ok(Page) }
/// }
/// ```
pub trait SelectedClose<S, F>: private::Sealed {
    /// The release report, with unit for every sink and every release without a close.
    type Settlement: 'static;
}

impl<S, F> SelectedClose<S, F> for AdapterRelease {
    type Settlement = ();
}

impl<S, F> SelectedClose<S, F> for AdapterConsumeClose
where
    S: SessionConsumeClose<Failure = F>,
{
    type Settlement = S::Settlement;
}

impl<S, F> SelectedClose<S, F> for AdapterRetainedClose
where
    S: SessionRetainedClose<Failure = F>,
{
    type Settlement = S::Settlement;
}

/// Selects the sendable close of session S with failure F (´[DESIGN-sig:operation:adapter-returns]´).
/// A sendable sink selects a close with the same failure and unit settlement.
///
/// ```
/// use pn_adapters::{AdapterConsumeClose, CallFailure, Closed, OfferedBytes, Returned,
///     SendSessionConsumeClose, SendSink, SendSinkSession, SinkState};
/// use pn_operation_account::Natural;
///
/// struct Fault<T>(T);
/// impl<T> CallFailure for Fault<T> {
///     type Phase = ();
///     type Subject = ();
///     type Detail = T;
///     fn phase(&self) -> &() { &() }
///     fn subject(&self) -> &() { &() }
///     fn detail(&self) -> &T { &self.0 }
/// }
///
/// struct Page;
/// impl SendSinkSession for Page {
///     type Failure = Fault<()>;
///     async fn append(&mut self, _: OfferedBytes<'_>) -> Result<Natural, Self::Failure> {
///         Err(Fault(()))
///     }
///     async fn flush(&mut self) -> Result<(), Self::Failure> { Ok(()) }
///     async fn finish(&mut self) -> Result<(), Self::Failure> { Ok(()) }
///     fn accepted_prefix(&self) -> Natural { Natural::from(0_u64) }
///     fn state(&self) -> SinkState { SinkState::Ready }
/// }
///
/// impl SendSessionConsumeClose for Page {
///     type Failure = Fault<()>;
///     type Residual = ();
///     type Settlement = ();
///     async fn close(self) -> Result<Closed<(), Self::Settlement>, (Self::Failure, Option<()>)> {
///         Ok(Closed { owner: None, settlement: Self::Settlement::default() })
///     }
/// }
///
/// struct Printer;
/// impl SendSink for Printer {
///     type Session = Page;
///     type Failure = Fault<()>;
///     type Closing = AdapterConsumeClose;
///     async fn begin(self) -> Result<Page, (Self::Failure, Returned<Self, Page>)> { Ok(Page) }
/// }
/// ```
///
/// A different closing failure breaks the role's bound.
///
/// ```compile_fail,E0271
/// use pn_adapters::{AdapterConsumeClose, CallFailure, Closed, OfferedBytes, Returned,
///     SendSessionConsumeClose, SendSink, SendSinkSession, SinkState};
/// use pn_operation_account::Natural;
///
/// struct Fault<T>(T);
/// impl<T> CallFailure for Fault<T> {
///     type Phase = ();
///     type Subject = ();
///     type Detail = T;
///     fn phase(&self) -> &() { &() }
///     fn subject(&self) -> &() { &() }
///     fn detail(&self) -> &T { &self.0 }
/// }
///
/// struct Page;
/// impl SendSinkSession for Page {
///     type Failure = Fault<()>;
///     async fn append(&mut self, _: OfferedBytes<'_>) -> Result<Natural, Self::Failure> {
///         Err(Fault(()))
///     }
///     async fn flush(&mut self) -> Result<(), Self::Failure> { Ok(()) }
///     async fn finish(&mut self) -> Result<(), Self::Failure> { Ok(()) }
///     fn accepted_prefix(&self) -> Natural { Natural::from(0_u64) }
///     fn state(&self) -> SinkState { SinkState::Ready }
/// }
///
/// impl SendSessionConsumeClose for Page {
///     type Failure = Fault<u8>;
///     type Residual = ();
///     type Settlement = ();
///     async fn close(self) -> Result<Closed<(), Self::Settlement>, (Self::Failure, Option<()>)> {
///         Ok(Closed { owner: None, settlement: Self::Settlement::default() })
///     }
/// }
///
/// struct Printer;
/// impl SendSink for Printer {
///     type Session = Page;
///     type Failure = Fault<()>;
///     type Closing = AdapterConsumeClose;
///     async fn begin(self) -> Result<Page, (Self::Failure, Returned<Self, Page>)> { Ok(Page) }
/// }
/// ```
///
/// A non-unit report also breaks that bound.
///
/// ```compile_fail,E0271
/// use pn_adapters::{AdapterConsumeClose, CallFailure, Closed, OfferedBytes, Returned,
///     SendSessionConsumeClose, SendSink, SendSinkSession, SinkState};
/// use pn_operation_account::Natural;
///
/// struct Fault<T>(T);
/// impl<T> CallFailure for Fault<T> {
///     type Phase = ();
///     type Subject = ();
///     type Detail = T;
///     fn phase(&self) -> &() { &() }
///     fn subject(&self) -> &() { &() }
///     fn detail(&self) -> &T { &self.0 }
/// }
///
/// struct Page;
/// impl SendSinkSession for Page {
///     type Failure = Fault<()>;
///     async fn append(&mut self, _: OfferedBytes<'_>) -> Result<Natural, Self::Failure> {
///         Err(Fault(()))
///     }
///     async fn flush(&mut self) -> Result<(), Self::Failure> { Ok(()) }
///     async fn finish(&mut self) -> Result<(), Self::Failure> { Ok(()) }
///     fn accepted_prefix(&self) -> Natural { Natural::from(0_u64) }
///     fn state(&self) -> SinkState { SinkState::Ready }
/// }
///
/// impl SendSessionConsumeClose for Page {
///     type Failure = Fault<()>;
///     type Residual = ();
///     type Settlement = u8;
///     async fn close(self) -> Result<Closed<(), Self::Settlement>, (Self::Failure, Option<()>)> {
///         Ok(Closed { owner: None, settlement: Self::Settlement::default() })
///     }
/// }
///
/// struct Printer;
/// impl SendSink for Printer {
///     type Session = Page;
///     type Failure = Fault<()>;
///     type Closing = AdapterConsumeClose;
///     async fn begin(self) -> Result<Page, (Self::Failure, Returned<Self, Page>)> { Ok(Page) }
/// }
/// ```
pub trait SendSelectedClose<S, F>: private::Sealed {
    /// The release report, with unit for every sink and every release without a close.
    type Settlement: 'static + Send;
}

impl<S, F> SendSelectedClose<S, F> for AdapterRelease {
    type Settlement = ();
}

impl<S, F> SendSelectedClose<S, F> for AdapterConsumeClose
where
    S: SendSessionConsumeClose<Failure = F>,
{
    type Settlement = S::Settlement;
}

impl<S, F> SendSelectedClose<S, F> for AdapterRetainedClose
where
    S: SendSessionRetainedClose<Failure = F>,
{
    type Settlement = S::Settlement;
}

type CloseResult<R, T, F> = Result<Closed<R, T>, (F, Option<R>)>;

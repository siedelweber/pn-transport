//! Selection and delivery of source octets (´[DESIGN-sig:operation:native-source]´).

use pn_operation_account::Natural;

use crate::{CallFailure, Returned, SelectedClose, SendSelectedClose};

/// Kind of input requested (´[DESIGN-sig:operation:native-source]´).
///
/// The three kinds of the published by-name route.
///
/// ```
/// use pn_adapters::ContentKind;
/// fn classify(value: ContentKind) -> u8 {
///     match value {
///         ContentKind::Cbor => 0,
///         ContentKind::Sdl => 1,
///         ContentKind::Operation => 2,
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContentKind {
    /// Encoded CBOR.
    Cbor,
    /// Raw SDL text.
    Sdl,
    /// Raw operation text.
    Operation,
}

/// Permission for effects (´[DESIGN-sig:operation:native-source]´).
/// The effect can be copied freely (´[DESIGN-sig:compatibility:public-bound-source]´).
///
/// `SourceEffect` requires a default outside the package.
///
/// ```
/// use pn_adapters::SourceEffect;
/// fn classify(value: SourceEffect) -> u8 {
///     match value {
///         SourceEffect::Private => 0,
///         SourceEffect::Serial => 1,
///         _ => 99,
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_adapters::SourceEffect;
/// fn classify(value: SourceEffect) -> u8 {
///     match value {
///         SourceEffect::Private => 0,
///         SourceEffect::Serial => 1,
///     }
/// }
/// ```
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceEffect {
    /// Discardable work.
    Private,
    /// Intended effects.
    Serial,
}

/// Delivery chosen for one selection (´[DESIGN-sig:operation:native-source]´).
///
/// `DeliveryForm` requires a default outside the package (´[DESIGN-sig:operation:adapter-binding]´).
///
/// ```
/// use pn_adapters::DeliveryForm;
/// fn classify(value: DeliveryForm) -> u8 {
///     match value {
///         DeliveryForm::Portions { .. } => 0,
///         DeliveryForm::Resident { .. } => 1,
///         _ => 99,
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_adapters::DeliveryForm;
/// fn classify(value: DeliveryForm) -> u8 {
///     match value {
///         DeliveryForm::Portions { .. } => 0,
///         DeliveryForm::Resident { .. } => 1,
///     }
/// }
/// ```
#[non_exhaustive]
#[derive(Debug, PartialEq, Eq)]
pub enum DeliveryForm {
    /// Consecutive byte portions of one requested input or, on a follow, of all material offered in scope.
    Portions {
        /// Greatest extent of a logical range. A portion may exceed it.
        range: Natural,
    },
    /// Whole items in batches.
    Resident {
        /// Declared bound on assembly, where supplied.
        assembly_bound: Option<Natural>,
    },
}

/// Name requested on this follow (´[DESIGN-sig:operation:native-source]´).
#[derive(Debug)]
pub struct RequestedName<'a> {
    /// Naming procedure.
    pub procedure: &'a str,
    /// Present exactly for a reproducible name.
    pub profile: Option<&'a str>,
    /// Requested digest octets.
    pub digest: &'a [u8],
}

/// Operands that bind one selection before begin (´[DESIGN-sig:operation:native-source]´).
pub struct ByteSourceSelection<'a, S: ?Sized> {
    /// Author's bound scope.
    pub scope: &'a S,
    /// Kind of the selected material.
    pub content_kind: ContentKind,
    /// How the material arrives.
    pub delivery_form: DeliveryForm,
    /// Permission for effects.
    pub effect_contract: SourceEffect,
    /// Present for a follow.
    pub requested: Option<RequestedName<'a>>,
}

impl<S: ?Sized> core::fmt::Debug for ByteSourceSelection<'_, S> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::unwritten((self, formatter))
    }
}

/// One member and any evidence specific to it (´[DESIGN-sig:operation:native-source]´).
///
/// A member can cross threads only if its material can (´[DESIGN-dec:compatibility:public-thread-promises]´).
///
/// ```
/// use pn_adapters::SourceMember;
/// fn transfer<T: Send>() {}
/// transfer::<SourceMember<Vec<u8>, ()>>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_adapters::SourceMember;
/// fn transfer<T: Send>() {}
/// transfer::<SourceMember<std::rc::Rc<u8>, ()>>();
/// ```
pub struct SourceMember<M, E> {
    /// Material of this member.
    pub octets: M,
    /// Evidence of this member alone.
    pub evidence: Option<E>,
}

impl<M, E> core::fmt::Debug for SourceMember<M, E> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::unwritten((self, formatter))
    }
}

/// Continuation or end after a resident batch (´[DESIGN-sig:operation:native-source]´).
///
/// `AfterBatch` requires a default outside the package (´[DESIGN-sig:operation:adapter-returns]´).
///
/// ```
/// use pn_adapters::AfterBatch;
/// fn classify(value: AfterBatch<(), ()>) -> u8 {
///     match value {
///         AfterBatch::Continues(_) => 0,
///         AfterBatch::Ends(_) => 1,
///         _ => 99,
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_adapters::AfterBatch;
/// fn classify(value: AfterBatch<(), ()>) -> u8 {
///     match value {
///         AfterBatch::Continues(_) => 0,
///         AfterBatch::Ends(_) => 1,
///     }
/// }
/// ```
#[non_exhaustive]
pub enum AfterBatch<C, Z> {
    /// Token for another call.
    Continues(C),
    /// Evidence of the ended scope.
    Ends(Z),
}

impl<C, Z> core::fmt::Debug for AfterBatch<C, Z> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::unwritten((self, formatter))
    }
}

/// Material or end of the selection. A portion carries no continuation (´[DESIGN-sig:operation:native-source]´).
///
/// `ByteSourceNext` requires a default outside the package (´[DESIGN-sig:operation:adapter-returns]´).
///
/// ```
/// use pn_adapters::ByteSourceNext;
/// fn classify(value: ByteSourceNext<(), (), (), ()>) -> u8 {
///     match value {
///         ByteSourceNext::Portion { .. } => 0,
///         ByteSourceNext::Batch { .. } => 1,
///         ByteSourceNext::End { .. } => 2,
///         _ => 99,
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_adapters::ByteSourceNext;
/// fn classify(value: ByteSourceNext<(), (), (), ()>) -> u8 {
///     match value {
///         ByteSourceNext::Portion { .. } => 0,
///         ByteSourceNext::Batch { .. } => 1,
///         ByteSourceNext::End { .. } => 2,
///     }
/// }
/// ```
#[non_exhaustive]
pub enum ByteSourceNext<M, E, C, Z> {
    /// Consecutive octets that can span several logical ranges.
    Portion {
        /// Consecutive octets.
        octets: M,
        /// Evidence of this portion.
        evidence: E,
    },
    /// Resident delivery of whole items.
    Batch {
        /// Members in delivery order.
        members: Vec<SourceMember<M, E>>,
        /// Evidence of the batch.
        evidence: E,
        /// What follows the batch.
        after: AfterBatch<C, Z>,
    },
    /// The selected scope has ended.
    End {
        /// One encoded item.
        scope: Z,
    },
}

impl<M, E, C, Z> core::fmt::Debug for ByteSourceNext<M, E, C, Z> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::unwritten((self, formatter))
    }
}

/// Durable session observations and the next return (´[DESIGN-sig:operation:native-source]´).
///
/// Material can borrow from the source. Evidence stays with the attempt after the source is gone
/// (´[DESIGN-dec:operation:evidence-ownership]´).
///
/// ```
/// use pn_adapters::{ByteSourceNext, ByteSourceSession, CallFailure};
/// struct Session<'a, F>(&'a [u8], F);
/// impl<'a, F: CallFailure> ByteSourceSession for Session<'a, F> {
///     type Material = &'a [u8];
///     type Evidence = Vec<u8>;
///     type Continuation = Vec<u8>;
///     type EndScope = Vec<u8>;
///     type Phase = ();
///     type Progress = ();
///     type Failure = F;
///
///     fn phase(&self) -> &() { &() }
///     fn progress(&self) -> &() { &() }
///     async fn next(&mut self) -> Result<ByteSourceNext<Self::Material, Self::Evidence,
///         Self::Continuation, Self::EndScope>, F> {
///         Ok(ByteSourceNext::Portion { octets: self.0, evidence: self.0.to_vec() })
///     }
/// }
/// ```
///
/// A loan from the source cannot serve as that evidence.
///
/// ```compile_fail,E0477
/// use pn_adapters::{ByteSourceNext, ByteSourceSession, CallFailure};
/// struct Session<'a, F>(&'a [u8], F);
/// impl<'a, F: CallFailure> ByteSourceSession for Session<'a, F> {
///     type Material = &'a [u8];
///     type Evidence = &'a [u8];
///     type Continuation = Vec<u8>;
///     type EndScope = Vec<u8>;
///     type Phase = ();
///     type Progress = ();
///     type Failure = F;
///
///     fn phase(&self) -> &() { &() }
///     fn progress(&self) -> &() { &() }
///     async fn next(&mut self) -> Result<ByteSourceNext<Self::Material, Self::Evidence,
///         Self::Continuation, Self::EndScope>, F> {
///         Ok(ByteSourceNext::Portion { octets: self.0, evidence: self.0 })
///     }
/// }
/// ```
// Justified: The native signature gives ordinary async methods and has a separate Send interface.
#[expect(async_fn_in_trait, reason = "The native signature has a separate Send twin")]
pub trait ByteSourceSession {
    /// Backing that lends the same octets on every call.
    type Material: AsRef<[u8]>;
    /// Owned evidence free of loans and closing duties.
    type Evidence: 'static;
    /// Token lending the same octets on each call.
    type Continuation: AsRef<[u8]>;
    /// One encoded item naming the ended scope.
    type EndScope: AsRef<[u8]>;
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
    async fn next(
        &mut self,
    ) -> Result<ByteSourceNext<Self::Material, Self::Evidence, Self::Continuation, Self::EndScope>, Self::Failure>;
}

/// Send form of `ByteSourceSession`. Durable session observations and the next return (´[DESIGN-sig:operation:native-source]´).
/// (´[DESIGN-sig:operation:erased-adapters]´).
pub trait SendByteSourceSession: Send {
    /// Backing that lends the same octets on every call.
    type Material: AsRef<[u8]> + Send;
    /// Owned evidence free of loans and closing duties.
    type Evidence: 'static + Send;
    /// Token lending the same octets on each call.
    type Continuation: AsRef<[u8]> + Send;
    /// One encoded item naming the ended scope.
    type EndScope: AsRef<[u8]> + Send;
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

/// Begins one source session (´[DESIGN-sig:operation:native-source]´).
///
/// ```
/// use pn_adapters::{AdapterRelease, CallFailure, Returned, Source, ByteSourceSession,
///     ByteSourceNext, ByteSourceSelection};
///
/// struct Empty<F>(F);
/// impl<F: CallFailure> Source for Empty<F> {
///     type Scope = ();
///     type Session = Self;
///     type Failure = F;
///     type Closing = AdapterRelease;
///
///     async fn begin(self, _: ByteSourceSelection<'_, ()>)
///         -> Result<Self, (F, Returned<Self, Self>)> {
///         Ok(self)
///     }
/// }
///
/// impl<F: CallFailure> ByteSourceSession for Empty<F> {
///     type Material = Vec<u8>;
///     type Evidence = ();
///     type Continuation = Vec<u8>;
///     type EndScope = Vec<u8>;
///     type Phase = ();
///     type Progress = ();
///     type Failure = F;
///
///     fn phase(&self) -> &() { &() }
///     fn progress(&self) -> &() { &() }
///     async fn next(&mut self)
///         -> Result<ByteSourceNext<Vec<u8>, (), Vec<u8>, Vec<u8>>, F> {
///         Ok(ByteSourceNext::End { scope: vec![0] })
///     }
/// }
/// ```
// Justified: The native signature gives ordinary async methods and has a separate Send interface.
#[expect(async_fn_in_trait, reason = "The native signature has a separate Send twin")]
pub trait Source: Sized {
    /// Domain lent by the host.
    type Scope: ?Sized;
    /// Session acquired on success.
    type Session: ByteSourceSession<Failure = Self::Failure>;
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
        selection: ByteSourceSelection<'_, Self::Scope>,
    ) -> Result<Self::Session, (Self::Failure, Returned<Self, Self::Session>)>;
}

/// Send form of Source. Begins one source session (´[DESIGN-sig:operation:native-source]´).
/// (´[DESIGN-sig:operation:erased-adapters]´).
/// (´[DESIGN-sig:operation:source-wire-custody]´).
pub trait SendSource: Sized + Send {
    /// Domain lent by the host.
    type Scope: ?Sized + Sync;
    /// Session acquired on success.
    type Session: SendByteSourceSession<Failure = Self::Failure>;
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
        selection: ByteSourceSelection<'_, Self::Scope>,
    ) -> impl Future<Output = crate::Begin<Self, Self::Session, Self::Failure>> + Send;
}

type NextResult<S> = Result<
    ByteSourceNext<
        <S as SendByteSourceSession>::Material,
        <S as SendByteSourceSession>::Evidence,
        <S as SendByteSourceSession>::Continuation,
        <S as SendByteSourceSession>::EndScope,
    >,
    <S as SendByteSourceSession>::Failure,
>;

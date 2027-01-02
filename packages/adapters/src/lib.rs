//! Native and erased byte services and their host declarations
//! (´[DESIGN-def:compatibility:public-homes-pn-adapters]´).
//!
//! A failed begin states which owner, if any, comes back. A session keeps its duty across
//! a borrowing call (´[DESIGN-sig:operation:source-wire-custody]´).

mod erased;
mod erased_sink;
mod erased_source;
mod erased_wire;
mod open;
mod returns;
mod sink;
mod source;
mod terms;
mod wire;

pub use erased::{
    ErasedAdapterFailure, ErasedEvidence, ErasedFuture, ErasedLoanSettlement, ErasedOctets, ErasedResidual,
    ErasedSourceSelection, SendErasedFuture, SendErasedLoanSettlement, SendErasedOctets,
};
pub use erased_sink::{
    ErasedOpenSink, ErasedSink, ErasedSinkConsumeClose, ErasedSinkRetainedClose, ErasedSinkSession, SendErasedOpenSink,
    SendErasedSink, SendErasedSinkConsumeClose, SendErasedSinkRetainedClose, SendErasedSinkSession,
};
pub use erased_source::{
    ErasedOpenSource, ErasedSource, ErasedSourceConsumeClose, ErasedSourceRetainedClose, ErasedSourceSession,
    SendErasedOpenSource, SendErasedSource, SendErasedSourceConsumeClose, SendErasedSourceRetainedClose, SendErasedSourceSession,
};
pub use erased_wire::{
    ErasedExchangeConsumeClose, ErasedExchangeRetainedClose, ErasedExchangeSession, ErasedOpenExchange, ErasedWire,
    SendErasedExchangeConsumeClose, SendErasedExchangeRetainedClose, SendErasedExchangeSession, SendErasedOpenExchange,
    SendErasedWire,
};
pub use open::{OpenSession, SessionEnd};

/// Shared operation vocabulary (´[DESIGN-dec:operation:vocabulary-and-provider-home]´).
pub mod operation {
    pub use pn_operation_account::{
        Allowance, Blocker, CommonFinding, CostFormula, CoverageDesignation, CoveragePlace, CoverageRequest, CoverageStatus,
        CoverageUnit, Dimension, Disposition, EntryRole, EventPlace, HostWorkEntry, InitialSpent, InvalidDescription, ItemPlace,
        Judgment, Limit, Natural, Obligation, Occurrence, PathStep, QuestionOrder, Raise, RefusalIdentity, RequestOrigin,
        RequestPlace, RootLevel, SettledPlace, SizeRefusal, SubjectRoot, SupplierPublication,
    };
}

pub use returns::{
    AdapterConsumeClose, AdapterRelease, AdapterRetainedClose, CallFailure, Closed, ClosingForm, Returned, SelectedClose,
    SendSelectedClose, SendSessionConsumeClose, SendSessionRetainedClose, SessionConsumeClose, SessionRetainedClose,
};
pub use sink::{
    CloseAuthority, LoanSettlement, OfferedBytes, RetainedBytes, SendLoanSettlement, SendSink, SendSinkSession, SessionBinding,
    Sink, SinkLoan, SinkSession, SinkState,
};
pub use source::{
    AfterBatch, ByteSourceNext, ByteSourceSelection, ByteSourceSession, ContentKind, DeliveryForm, RequestedName,
    SendByteSourceSession, SendSource, Source, SourceEffect, SourceMember,
};
pub use terms::{ConsumerAdapter, DeliveryKind, SourceTerms, WireTerms};
pub use wire::{
    ExchangeNext, ExchangeSession, FramingStatus, MaterialStatus, SendExchangeSession, SendWire, Wire, WireReplies, WireRequest,
};

// Justified: Only signatures awaiting their bodies call this function.
#[expect(clippy::unimplemented, reason = "The signatures await their bodies")]
fn unwritten<T>(_operands: T) -> ! {
    unimplemented!()
}

type Begin<O, S, F> = Result<S, (F, Returned<O, S>)>;

//! Native byte services and their host declarations
//! (´[DESIGN-def:compatibility:public-homes-pn-adapters]´).
//!
//! A failed begin states which owner, if any, comes back. A session keeps its duty across
//! a borrowing call (´[DESIGN-sig:operation:source-wire-custody]´).

mod returns;
mod sink;
mod source;
mod terms;
mod wire;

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

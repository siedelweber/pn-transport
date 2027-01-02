//! Hidden author values at the public boundary (´[DESIGN-verif:operation:witnesses-adapter-shapes]´).

use core::fmt::Display;
use pn_adapters::{
    ErasedAdapterFailure, ErasedEvidence, ErasedFuture, ErasedOctets, ErasedOpenSink, ErasedSink, ErasedSinkSession,
    OfferedBytes, OpenSession, Returned, SendErasedFuture, SendErasedOctets, SendErasedOpenSink, SendErasedSink,
    SendErasedSinkSession, SinkState, operation::Natural,
};
use std::task::{Context, Poll, Waker};

struct Issue<'a>(&'a [u8]);

impl<'s> ErasedAdapterFailure<'s> for Issue<'s> {
    fn phase(&self) -> &(dyn Display + 's) {
        &"flush"
    }
    fn subject(&self) -> &(dyn Display + 's) {
        &"output"
    }
    fn detail(&self) -> &(dyn Display + 's) {
        &"full"
    }
    fn reached(&self) -> Option<&[u8]> {
        Some(self.0)
    }
}

struct Reject<'s>(&'s [u8]);
struct Accept<'s>(&'s [u8]);

/// A ready author completes one poll.
fn run<T>(mut call: ErasedFuture<'_, T>) -> Result<T, &'static str> {
    match call.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => Ok(value),
        Poll::Pending => Err("A ready author suspended"),
    }
}

type Fault<'s> = Box<dyn ErasedAdapterFailure<'s> + 's>;
type Owner<'s> = Box<dyn ErasedSink<'s> + 's>;
type Start<'s> = Result<ErasedOpenSink<'s>, (Fault<'s>, Returned<Owner<'s>, ErasedOpenSink<'s>>)>;

impl<'s> ErasedSink<'s> for Reject<'s> {
    fn begin(self: Box<Self>) -> ErasedFuture<'s, Start<'s>>
    where
        Self: 's,
    {
        Box::pin(async move { Ok(ErasedOpenSink::Release(self)) })
    }
}
impl<'s> ErasedSinkSession<'s> for Reject<'s> {
    fn accepted_prefix(&self) -> Natural {
        Natural::from(0_u64)
    }
    fn state(&self) -> SinkState {
        SinkState::Ready
    }
    fn append<'a>(&'a mut self, _: OfferedBytes<'a>) -> ErasedFuture<'a, Result<Natural, Fault<'s>>> {
        Box::pin(async { Ok(Natural::from(0_u64)) })
    }
    fn flush(&mut self) -> ErasedFuture<'_, Result<(), Fault<'s>>> {
        Box::pin(async move { Err(Box::new(Issue(self.0)) as Fault<'s>) })
    }
    fn finish(&mut self) -> ErasedFuture<'_, Result<(), Fault<'s>>> {
        Box::pin(async { Ok(()) })
    }
}

impl<'s> ErasedSink<'s> for Accept<'s> {
    fn begin(self: Box<Self>) -> ErasedFuture<'s, Start<'s>>
    where
        Self: 's,
    {
        Box::pin(async move { Ok(ErasedOpenSink::Release(self)) })
    }
}
impl<'s> ErasedSinkSession<'s> for Accept<'s> {
    fn accepted_prefix(&self) -> Natural {
        Natural::from(1_u64)
    }
    fn state(&self) -> SinkState {
        SinkState::Ready
    }
    fn append<'a>(&'a mut self, _: OfferedBytes<'a>) -> ErasedFuture<'a, Result<Natural, Fault<'s>>> {
        Box::pin(async { Ok(Natural::from(0_u64)) })
    }
    fn flush(&mut self) -> ErasedFuture<'_, Result<(), Fault<'s>>> {
        Box::pin(async move {
            assert_eq!(self.0, b"other");
            Ok(())
        })
    }
    fn finish(&mut self) -> ErasedFuture<'_, Result<(), Fault<'s>>> {
        Box::pin(async { Ok(()) })
    }
}

/// A refused flush leaves the neighbouring local session usable.
/// ´test:integration:hidden-flush-neighbours´
#[test]
fn hidden_flush_neighbours() -> Result<(), &'static str> {
    let prefix = [7_u8, 1];
    let adjacent = *b"other";
    let owners: [Owner<'_>; 2] = [Box::new(Reject(&prefix)), Box::new(Accept(&adjacent))];
    let pair = owners.map(|owner| run(owner.begin()));
    let [Ok(Ok(OpenSession::Release(mut one))), Ok(Ok(OpenSession::Release(mut two)))] = pair else {
        return Err("Expected two release sessions");
    };
    assert!(one.binding().is_none());
    let Err(failure) = run(one.flush())? else {
        return Err("The first author accepted the flush");
    };
    assert_eq!(pn_adapters::CallFailure::phase(&failure).to_string(), "flush");
    assert_eq!(pn_adapters::CallFailure::subject(&failure).to_string(), "output");
    assert_eq!(pn_adapters::CallFailure::detail(&failure).to_string(), "full");
    assert_eq!(pn_adapters::CallFailure::reached(&failure), Some(&[7_u8, 1][..]));
    assert_eq!(one.accepted_prefix(), Natural::from(0_u64));
    assert!(run(two.flush())?.is_ok());
    assert_eq!(two.accepted_prefix(), Natural::from(1_u64));
    Ok(())
}

type SendFault<'s> = Box<dyn ErasedAdapterFailure<'s> + Send + 's>;
type SendOwner<'s> = Box<dyn SendErasedSink<'s> + 's>;
type SendStart<'s> = Result<SendErasedOpenSink<'s>, (SendFault<'s>, Returned<SendOwner<'s>, SendErasedOpenSink<'s>>)>;

impl<'s> SendErasedSink<'s> for Reject<'s> {
    fn begin(self: Box<Self>) -> SendErasedFuture<'s, SendStart<'s>>
    where
        Self: 's,
    {
        Box::pin(async move { Ok(SendErasedOpenSink::Release(self)) })
    }
}
impl<'s> SendErasedSinkSession<'s> for Reject<'s> {
    fn accepted_prefix(&self) -> Natural {
        Natural::from(0_u64)
    }
    fn state(&self) -> SinkState {
        SinkState::Ready
    }
    fn append<'a>(&'a mut self, _: OfferedBytes<'a>) -> SendErasedFuture<'a, Result<Natural, SendFault<'s>>> {
        Box::pin(async { Ok(Natural::from(0_u64)) })
    }
    fn flush(&mut self) -> SendErasedFuture<'_, Result<(), SendFault<'s>>> {
        Box::pin(async move { Err(Box::new(Issue(self.0)) as SendFault<'s>) })
    }
    fn finish(&mut self) -> SendErasedFuture<'_, Result<(), SendFault<'s>>> {
        Box::pin(async { Ok(()) })
    }
}

impl<'s> SendErasedSink<'s> for Accept<'s> {
    fn begin(self: Box<Self>) -> SendErasedFuture<'s, SendStart<'s>>
    where
        Self: 's,
    {
        Box::pin(async move { Ok(SendErasedOpenSink::Release(self)) })
    }
}
impl<'s> SendErasedSinkSession<'s> for Accept<'s> {
    fn accepted_prefix(&self) -> Natural {
        Natural::from(1_u64)
    }
    fn state(&self) -> SinkState {
        SinkState::Ready
    }
    fn append<'a>(&'a mut self, _: OfferedBytes<'a>) -> SendErasedFuture<'a, Result<Natural, SendFault<'s>>> {
        Box::pin(async { Ok(Natural::from(0_u64)) })
    }
    fn flush(&mut self) -> SendErasedFuture<'_, Result<(), SendFault<'s>>> {
        Box::pin(async move {
            assert_eq!(self.0, b"other");
            Ok(())
        })
    }
    fn finish(&mut self) -> SendErasedFuture<'_, Result<(), SendFault<'s>>> {
        Box::pin(async { Ok(()) })
    }
}

// Justified: This scoped thread polls only the witness future and joins before the test returns.
#[expect(
    clippy::disallowed_methods,
    reason = "The consumer test checks actual migration inside its own scope"
)]
fn travel<T: Send>(call: SendErasedFuture<'_, T>) -> Result<T, &'static str> {
    std::thread::scope(|scope| match scope.spawn(move || run(call)).join() {
        Ok(value) => value,
        Err(payload) => std::panic::resume_unwind(payload),
    })
}

/// A refused flush leaves the neighbouring sendable session usable.
/// ´test:integration:send-hidden-flush-neighbours´
#[test]
fn send_hidden_flush_neighbours() -> Result<(), &'static str> {
    let prefix = [7_u8, 1];
    let adjacent = *b"other";
    let owners: [SendOwner<'_>; 2] = [Box::new(Reject(&prefix)), Box::new(Accept(&adjacent))];
    let pair = owners.map(|owner| travel(owner.begin()));
    let [Ok(Ok(OpenSession::Release(mut one))), Ok(Ok(OpenSession::Release(mut two)))] = pair else {
        return Err("Expected two release sessions");
    };
    assert!(one.binding().is_none());
    let Err(failure) = travel(one.flush())? else {
        return Err("The first author accepted the flush");
    };
    assert_eq!(pn_adapters::CallFailure::phase(&failure).to_string(), "flush");
    assert_eq!(pn_adapters::CallFailure::subject(&failure).to_string(), "output");
    assert_eq!(pn_adapters::CallFailure::detail(&failure).to_string(), "full");
    assert_eq!(pn_adapters::CallFailure::reached(&failure), Some(&[7_u8, 1][..]));
    assert_eq!(one.accepted_prefix(), Natural::from(0_u64));
    assert!(travel(two.flush())?.is_ok());
    assert_eq!(two.accepted_prefix(), Natural::from(1_u64));
    Ok(())
}

/// Stored octets and evidence lend exactly the submitted values.
/// ´test:integration:erased-owners-lend-inputs´
#[test]
fn erased_owners_lend_inputs() {
    let input = [1_u8, 0, 9];
    let local = ErasedOctets::new(input.as_slice());
    let send = SendErasedOctets::new(input.as_slice());
    assert_eq!(local.as_ref(), &[1, 0, 9]);
    assert_eq!(send.as_ref(), &[1, 0, 9]);
    assert!(core::ptr::eq(local.as_ref(), input.as_slice()));
    assert!(core::ptr::eq(send.as_ref(), input.as_slice()));
    let text = ErasedEvidence::new(String::from("a\0é"));
    assert_eq!(text.as_ref(), "a\0é");
    let empty = ErasedEvidence::new(String::new());
    assert_eq!(empty.as_ref(), "");
}

/// Each shared name denotes the account's type.
/// ´test:integration:operation-reexports-share-types´
#[test]
fn operation_reexports_share_types() {
    fn same<T>(_: fn(T) -> T) {}
    same::<pn_adapters::operation::Allowance>(core::convert::identity::<pn_operation_account::Allowance>);
    same::<pn_adapters::operation::CloseAuthority>(core::convert::identity::<pn_operation_account::CloseAuthority>);
    same::<pn_adapters::operation::Dimension>(core::convert::identity::<pn_operation_account::Dimension>);
    same::<pn_adapters::operation::HostWorkEntry>(core::convert::identity::<pn_operation_account::HostWorkEntry>);
    same::<pn_adapters::operation::InitialSpent>(core::convert::identity::<pn_operation_account::InitialSpent>);
    same::<pn_adapters::operation::Limit>(core::convert::identity::<pn_operation_account::Limit>);
    same::<pn_adapters::operation::Natural>(core::convert::identity::<pn_operation_account::Natural>);
    same::<pn_adapters::operation::Raise>(core::convert::identity::<pn_operation_account::Raise>);
    same::<pn_adapters::operation::SizeRefusal>(core::convert::identity::<pn_operation_account::SizeRefusal>);
    same::<pn_adapters::operation::CostFormula>(core::convert::identity::<pn_operation_account::CostFormula>);
    same::<pn_adapters::operation::SupplierPublication>(core::convert::identity::<pn_operation_account::SupplierPublication>);
    same::<pn_adapters::operation::CoverageStatus>(core::convert::identity::<pn_operation_account::CoverageStatus>);
    same::<pn_adapters::operation::Disposition>(core::convert::identity::<pn_operation_account::Disposition>);
    same::<pn_adapters::operation::EntryRole>(core::convert::identity::<pn_operation_account::EntryRole>);
    same::<pn_adapters::operation::InvalidDescription>(core::convert::identity::<pn_operation_account::InvalidDescription>);
    same::<pn_adapters::operation::Judgment>(core::convert::identity::<pn_operation_account::Judgment>);
    same::<pn_adapters::operation::Occurrence>(core::convert::identity::<pn_operation_account::Occurrence>);
    same::<pn_adapters::operation::PathStep>(core::convert::identity::<pn_operation_account::PathStep>);
    same::<pn_adapters::operation::RootLevel>(core::convert::identity::<pn_operation_account::RootLevel>);
    same::<pn_adapters::operation::SubjectRoot>(core::convert::identity::<pn_operation_account::SubjectRoot>);
    same::<pn_adapters::operation::EventPlace>(core::convert::identity::<pn_operation_account::EventPlace>);
    same::<pn_adapters::operation::ItemPlace>(core::convert::identity::<pn_operation_account::ItemPlace>);
    same::<pn_adapters::operation::QuestionOrder>(core::convert::identity::<pn_operation_account::QuestionOrder>);
    same::<pn_adapters::operation::SettledPlace>(core::convert::identity::<pn_operation_account::SettledPlace>);
}
/// The six aliases meet their session bounds and the three sendable aliases meet Send.
/// ´test:integration:open-aliases-keep-role-contracts´
#[test]
fn open_aliases_keep_role_contracts() {
    use pn_adapters::{
        ByteSourceSession, ErasedOpenExchange, ErasedOpenSource, ErasedSourceSelection, ExchangeSession, SendByteSourceSession,
        SendErasedOpenExchange, SendErasedOpenSource, SendExchangeSession, SendSinkSession, SessionEnd, SinkSession,
    };
    fn sink<T: SinkSession>() {}
    fn source<T: ByteSourceSession>() {}
    fn wire<T: ExchangeSession>() {}
    fn send_sink<T: SendSinkSession>() {}
    fn send_source<T: SendByteSourceSession>() {}
    fn send_wire<T: SendExchangeSession>() {}
    fn shown<T: core::fmt::Debug>() {}
    fn both<T: Send + Sync>() {}
    fn mobile<T: Send>() {}
    sink::<ErasedOpenSink<'_>>();
    send_sink::<SendErasedOpenSink<'_>>();
    source::<ErasedOpenSource<'_>>();
    send_source::<SendErasedOpenSource<'_>>();
    wire::<ErasedOpenExchange<'_>>();
    send_wire::<SendErasedOpenExchange<'_>>();
    shown::<OpenSession<Issue<'_>, Issue<'_>, Issue<'_>>>();
    shown::<SessionEnd<Issue<'_>, Issue<'_>, Issue<'_>>>();
    shown::<ErasedOctets<'_>>();
    shown::<SendErasedOctets<'_>>();
    both::<ErasedEvidence>();
    both::<ErasedSourceSelection<'_>>();
    mobile::<SendErasedOctets<'_>>();
    mobile::<SendErasedOpenSink<'_>>();
    mobile::<SendErasedOpenSource<'_>>();
    mobile::<SendErasedOpenExchange<'_>>();
}

struct Page<'a>(&'a [u8]);

impl<'s> pn_adapters::ErasedSourceSession<'s> for Page<'s> {
    fn phase(&self) -> &(dyn Display + 's) {
        &"batch"
    }
    fn progress(&self) -> &(dyn Display + 's) {
        &"member"
    }
    fn next<'a>(
        &'a mut self,
    ) -> ErasedFuture<
        'a,
        Result<pn_adapters::ByteSourceNext<ErasedOctets<'s>, ErasedEvidence, ErasedOctets<'s>, ErasedOctets<'s>>, Fault<'s>>,
    > {
        Box::pin(async move {
            Ok(pn_adapters::ByteSourceNext::Portion {
                octets: ErasedOctets::new(self.0),
                evidence: ErasedEvidence::new(String::from("portion text")),
            })
        })
    }
}

/// A returned portion survives the author's call and lends its evidence text.
/// ´test:integration:hidden-source-keeps-material-and-evidence´
#[test]
fn hidden_source_keeps_material_and_evidence() -> Result<(), &'static str> {
    let backing = [3_u8, 6];
    let mut page: Box<dyn pn_adapters::ErasedSourceSession<'_> + '_> = Box::new(Page(&backing));
    let event = run(page.next())?;
    drop(page);
    let Ok(pn_adapters::ByteSourceNext::Portion { octets, evidence }) = event else {
        return Err("Expected one portion");
    };
    assert_eq!(octets.as_ref(), &[3, 6]);
    assert_eq!(evidence.as_ref(), "portion text");
    Ok(())
}

use pn_adapters::{
    ByteSourceNext, Closed, ContentKind, DeliveryForm, ErasedLoanSettlement, ErasedOpenExchange, ErasedOpenSource,
    ErasedResidual, ErasedSinkConsumeClose, ErasedSinkRetainedClose, ErasedSource, ErasedSourceConsumeClose,
    ErasedSourceSelection, ErasedSourceSession, ErasedWire, SendErasedLoanSettlement, SendErasedOpenExchange,
    SendErasedOpenSource, SendErasedSinkConsumeClose, SendErasedSinkRetainedClose, SendErasedSource,
    SendErasedSourceConsumeClose, SendErasedSourceSession, SendErasedWire, SourceEffect, WireRequest,
};

/// Printing and lending keep every scalar even with padding and truncation requests.
/// ´test:integration:declared-evidence-keeps-text´
#[test]
fn declared_evidence_keeps_text() {
    let report = ErasedEvidence::new(String::from("π\0語\n"));
    assert_eq!(report.as_ref(), "π\0語\n");
    assert_eq!(report.to_string(), "π\0語\n");
    assert_eq!(format!("{report:*^24.1}"), "π\0語\n");
    assert_eq!(format!("{report:.0}"), "π\0語\n");
    let empty = ErasedEvidence::new(String::new());
    assert_eq!(format!("{empty:11}"), "");
}

struct Unopened;
struct Partial;
struct Feed;
struct Reads {
    batch_sent: bool,
}
struct Channel;
struct Settlement;

const fn request_selection() -> ErasedSourceSelection<'static> {
    ErasedSourceSelection {
        content_kind: ContentKind::Cbor,
        delivery_form: DeliveryForm::Resident { assembly_bound: None },
        effect_contract: SourceEffect::Private,
        requested: None,
    }
}

impl<'s> ErasedSink<'s> for Unopened {
    fn begin(self: Box<Self>) -> ErasedFuture<'s, Start<'s>>
    where
        Self: 's,
    {
        Box::pin(async move { Err((Box::new(Issue(b"early")) as Fault<'s>, Returned::Original(self as Owner<'s>))) })
    }
}
impl<'s> ErasedSink<'s> for Partial {
    fn begin(self: Box<Self>) -> ErasedFuture<'s, Start<'s>>
    where
        Self: 's,
    {
        Box::pin(async move {
            Err((
                Box::new(Issue(b"late")) as Fault<'s>,
                Returned::Session(ErasedOpenSink::RetainedClose(Box::new(Reject(b"cell")))),
            ))
        })
    }
}

impl<'s> ErasedSinkConsumeClose<'s> for Accept<'s> {
    fn close(
        self: Box<Self>,
    ) -> ErasedFuture<'s, Result<Closed<Box<dyn ErasedResidual + 's>, ()>, (Fault<'s>, Option<Box<dyn ErasedResidual + 's>>)>>
    where
        Self: 's,
    {
        Box::pin(async move {
            let owner: Box<dyn ErasedResidual + 's> = self;
            Ok(Closed {
                owner: Some(owner),
                settlement: (),
            })
        })
    }
}

impl<'s> ErasedSinkRetainedClose<'s> for Reject<'s> {
    fn close_retained(&mut self) -> ErasedFuture<'_, Result<(), Fault<'s>>> {
        Box::pin(async move { Err(Box::new(Issue(self.0)) as Fault<'s>) })
    }
}

/// Begin returns custody at each stage. The two close calls expose a failure and a residual owner.
/// ´test:integration:author-custody´
#[test]
fn author_custody() -> Result<(), &'static str> {
    let original: Owner<'_> = Box::new(Unopened);
    let Err((fault, Returned::Original(back))) = run(original.begin())? else {
        return Err("Expected original");
    };
    assert_eq!(fault.reached(), Some(b"early".as_slice()));
    assert!(matches!(run(back.begin())?, Err((_, Returned::Original(_)))));
    let partial: Owner<'_> = Box::new(Partial);
    let Err((late, Returned::Session(OpenSession::RetainedClose(mut retained)))) = run(partial.begin())? else {
        return Err("Expected partial session");
    };
    assert_eq!(late.reached(), Some(b"late".as_slice()));
    let Err(problem) = run(retained.close_retained())? else {
        return Err("Expected a retained failure");
    };
    assert_eq!(problem.reached(), Some(b"cell".as_slice()));
    assert_eq!(retained.accepted_prefix(), Natural::from(0_u64));
    let owned: Box<dyn ErasedSinkConsumeClose<'_>> = Box::new(Accept(b"other"));
    let Ok(report) = run(owned.close())? else {
        return Err("Expected a consuming close");
    };
    assert!(report.owner.is_some());
    Ok(())
}

type Intake<'s> = Result<ErasedOpenSource<'s>, (Fault<'s>, Returned<Box<dyn ErasedSource<'s> + 's>, ErasedOpenSource<'s>>)>;
impl<'s> ErasedSource<'s> for Feed {
    fn scope(&self) -> &'s (dyn Display + 's) {
        &"catalogue"
    }
    fn begin<'a>(self: Box<Self>, _: ErasedSourceSelection<'a>) -> ErasedFuture<'a, Intake<'s>>
    where
        's: 'a,
        Self: 'a,
    {
        Box::pin(async { Ok(ErasedOpenSource::ConsumeClose(Box::new(Reads { batch_sent: false }))) })
    }
}
type Event<'s> = ByteSourceNext<ErasedOctets<'s>, ErasedEvidence, ErasedOctets<'s>, ErasedOctets<'s>>;
impl<'s> ErasedSourceSession<'s> for Reads {
    fn phase(&self) -> &(dyn Display + 's) {
        &"read"
    }
    fn progress(&self) -> &(dyn Display + 's) {
        &"end"
    }
    fn next<'a>(&'a mut self) -> ErasedFuture<'a, Result<Event<'s>, Fault<'s>>> {
        Box::pin(async move {
            if !self.batch_sent {
                self.batch_sent = true;
                return Ok(ByteSourceNext::Batch {
                    members: vec![pn_adapters::SourceMember {
                        octets: ErasedOctets::new([0x0a_u8]),
                        evidence: Some(ErasedEvidence::new(String::from("member"))),
                    }],
                    evidence: ErasedEvidence::new(String::from("batch")),
                    after: pn_adapters::AfterBatch::Continues(ErasedOctets::new([0x01_u8])),
                });
            }
            Ok(ByteSourceNext::End {
                scope: ErasedOctets::new([0x81_u8, 1]),
            })
        })
    }
}
impl<'s> ErasedSourceConsumeClose<'s> for Reads {
    fn close(
        self: Box<Self>,
    ) -> ErasedFuture<
        's,
        Result<Closed<Box<dyn ErasedResidual + 's>, ErasedEvidence>, (Fault<'s>, Option<Box<dyn ErasedResidual + 's>>)>,
    >
    where
        Self: 's,
    {
        Box::pin(async {
            Ok(Closed {
                owner: None,
                settlement: ErasedEvidence::new(String::from("settled")),
            })
        })
    }
}

/// The scope survives begin and differs from the text returned by close.
/// ´test:integration:author-scope´
#[test]
fn author_scope() -> Result<(), &'static str> {
    let service: Box<dyn ErasedSource<'_>> = Box::new(Feed);
    let scope = service.scope();
    let Ok(OpenSession::ConsumeClose(mut reader)) = run(service.begin(request_selection()))? else {
        return Err("Expected a source");
    };
    let Ok(ByteSourceNext::Batch {
        members,
        evidence,
        after: pn_adapters::AfterBatch::Continues(token),
    }) = run(reader.next())?
    else {
        return Err("Expected one continuing batch");
    };
    let [member] = members.as_slice() else {
        return Err("Expected a single member");
    };
    assert_eq!(member.octets.as_ref(), &[0x0a]);
    assert_eq!(member.evidence.as_ref().map(AsRef::as_ref), Some("member"));
    assert_eq!(evidence.as_ref(), "batch");
    assert_eq!(token.as_ref(), &[1]);
    let Ok(ByteSourceNext::End { scope: ended }) = run(reader.next())? else {
        return Err("Expected the selected end");
    };
    assert_eq!(ended.as_ref(), &[0x81, 1]);
    let Ok(report) = run(reader.close())? else {
        return Err("Expected close evidence");
    };
    assert_eq!(scope.to_string(), "catalogue");
    assert_eq!(report.settlement.as_ref(), "settled");
    assert!(report.owner.is_none());
    Ok(())
}

type Exchange<'s> = Result<ErasedOpenExchange<'s>, (Fault<'s>, Returned<Box<dyn ErasedWire<'s> + 's>, ErasedOpenExchange<'s>>)>;
impl<'s> ErasedWire<'s> for Channel {
    fn begin<'a>(self: Box<Self>, _: WireRequest<'a>) -> ErasedFuture<'a, Exchange<'s>>
    where
        's: 'a,
        Self: 'a,
    {
        Box::pin(async move {
            Err((
                Box::new(Issue(b"wire")) as Fault<'s>,
                Returned::Original(self as Box<dyn ErasedWire<'s> + 's>),
            ))
        })
    }
}
impl<'s> ErasedLoanSettlement<'s> for Settlement {
    fn settle_loans(&mut self) -> ErasedFuture<'_, Result<(), Fault<'s>>> {
        Box::pin(async { Ok(()) })
    }
}

impl<'s> SendErasedSink<'s> for Unopened {
    fn begin(self: Box<Self>) -> SendErasedFuture<'s, SendStart<'s>>
    where
        Self: 's,
    {
        Box::pin(async move {
            Err((
                Box::new(Issue(b"early")) as SendFault<'s>,
                Returned::Original(self as SendOwner<'s>),
            ))
        })
    }
}
impl<'s> SendErasedSink<'s> for Partial {
    fn begin(self: Box<Self>) -> SendErasedFuture<'s, SendStart<'s>>
    where
        Self: 's,
    {
        Box::pin(async move {
            Err((
                Box::new(Issue(b"late")) as SendFault<'s>,
                Returned::Session(SendErasedOpenSink::RetainedClose(Box::new(Reject(b"cell")))),
            ))
        })
    }
}

impl<'s> SendErasedSinkConsumeClose<'s> for Accept<'s> {
    fn close(
        self: Box<Self>,
    ) -> SendErasedFuture<
        's,
        Result<Closed<Box<dyn ErasedResidual + Send + 's>, ()>, (SendFault<'s>, Option<Box<dyn ErasedResidual + Send + 's>>)>,
    >
    where
        Self: 's,
    {
        Box::pin(async move {
            let owner: Box<dyn ErasedResidual + Send + 's> = self;
            Ok(Closed {
                owner: Some(owner),
                settlement: (),
            })
        })
    }
}

impl<'s> SendErasedSinkRetainedClose<'s> for Reject<'s> {
    fn close_retained(&mut self) -> SendErasedFuture<'_, Result<(), SendFault<'s>>> {
        Box::pin(async move { Err(Box::new(Issue(self.0)) as SendFault<'s>) })
    }
}

/// Begin returns custody at each stage. The two close calls expose a failure and a residual owner.
/// ´test:integration:send-author-custody´
#[test]
fn send_author_custody() -> Result<(), &'static str> {
    let original: SendOwner<'_> = Box::new(Unopened);
    let Err((fault, Returned::Original(back))) = travel(original.begin())? else {
        return Err("Expected original");
    };
    assert_eq!(fault.reached(), Some(b"early".as_slice()));
    assert!(matches!(travel(back.begin())?, Err((_, Returned::Original(_)))));
    let partial: SendOwner<'_> = Box::new(Partial);
    let Err((late, Returned::Session(OpenSession::RetainedClose(mut retained)))) = travel(partial.begin())? else {
        return Err("Expected partial session");
    };
    assert_eq!(late.reached(), Some(b"late".as_slice()));
    let Err(problem) = travel(retained.close_retained())? else {
        return Err("Expected a retained failure");
    };
    assert_eq!(problem.reached(), Some(b"cell".as_slice()));
    assert_eq!(retained.accepted_prefix(), Natural::from(0_u64));
    let owned: Box<dyn SendErasedSinkConsumeClose<'_>> = Box::new(Accept(b"other"));
    let Ok(report) = travel(owned.close())? else {
        return Err("Expected a consuming close");
    };
    assert!(report.owner.is_some());
    Ok(())
}

type SendIntake<'s> = Result<
    SendErasedOpenSource<'s>,
    (
        SendFault<'s>,
        Returned<Box<dyn SendErasedSource<'s> + 's>, SendErasedOpenSource<'s>>,
    ),
>;
impl<'s> SendErasedSource<'s> for Feed {
    fn scope(&self) -> &'s (dyn Display + Sync + 's) {
        &"catalogue"
    }
    fn begin<'a>(self: Box<Self>, _: ErasedSourceSelection<'a>) -> SendErasedFuture<'a, SendIntake<'s>>
    where
        's: 'a,
        Self: 'a,
    {
        Box::pin(async { Ok(SendErasedOpenSource::ConsumeClose(Box::new(Reads { batch_sent: false }))) })
    }
}
type SendEvent<'s> = ByteSourceNext<SendErasedOctets<'s>, ErasedEvidence, SendErasedOctets<'s>, SendErasedOctets<'s>>;
impl<'s> SendErasedSourceSession<'s> for Reads {
    fn phase(&self) -> &(dyn Display + 's) {
        &"read"
    }
    fn progress(&self) -> &(dyn Display + 's) {
        &"end"
    }
    fn next<'a>(&'a mut self) -> SendErasedFuture<'a, Result<SendEvent<'s>, SendFault<'s>>> {
        Box::pin(async move {
            if !self.batch_sent {
                self.batch_sent = true;
                return Ok(ByteSourceNext::Batch {
                    members: vec![pn_adapters::SourceMember {
                        octets: SendErasedOctets::new([0x0a_u8]),
                        evidence: Some(ErasedEvidence::new(String::from("member"))),
                    }],
                    evidence: ErasedEvidence::new(String::from("batch")),
                    after: pn_adapters::AfterBatch::Continues(SendErasedOctets::new([0x01_u8])),
                });
            }
            Ok(ByteSourceNext::End {
                scope: SendErasedOctets::new([0x81_u8, 1]),
            })
        })
    }
}
impl<'s> SendErasedSourceConsumeClose<'s> for Reads {
    fn close(
        self: Box<Self>,
    ) -> SendErasedFuture<
        's,
        Result<
            Closed<Box<dyn ErasedResidual + Send + 's>, ErasedEvidence>,
            (SendFault<'s>, Option<Box<dyn ErasedResidual + Send + 's>>),
        >,
    >
    where
        Self: 's,
    {
        Box::pin(async {
            Ok(Closed {
                owner: None,
                settlement: ErasedEvidence::new(String::from("settled")),
            })
        })
    }
}

/// The scope survives begin and differs from the text returned by close.
/// ´test:integration:send-author-scope´
#[test]
fn send_author_scope() -> Result<(), &'static str> {
    let service: Box<dyn SendErasedSource<'_>> = Box::new(Feed);
    let scope = service.scope();
    let Ok(OpenSession::ConsumeClose(mut reader)) = travel(service.begin(request_selection()))? else {
        return Err("Expected a source");
    };
    let Ok(ByteSourceNext::Batch {
        members,
        evidence,
        after: pn_adapters::AfterBatch::Continues(token),
    }) = travel(reader.next())?
    else {
        return Err("Expected one continuing batch");
    };
    let [member] = members.as_slice() else {
        return Err("Expected a single member");
    };
    assert_eq!(member.octets.as_ref(), &[0x0a]);
    assert_eq!(member.evidence.as_ref().map(AsRef::as_ref), Some("member"));
    assert_eq!(evidence.as_ref(), "batch");
    assert_eq!(token.as_ref(), &[1]);
    let Ok(ByteSourceNext::End { scope: ended }) = travel(reader.next())? else {
        return Err("Expected the selected end");
    };
    assert_eq!(ended.as_ref(), &[0x81, 1]);
    let Ok(report) = travel(reader.close())? else {
        return Err("Expected close evidence");
    };
    assert_eq!(scope.to_string(), "catalogue");
    assert_eq!(report.settlement.as_ref(), "settled");
    assert!(report.owner.is_none());
    Ok(())
}

type SendExchange<'s> = Result<
    SendErasedOpenExchange<'s>,
    (
        SendFault<'s>,
        Returned<Box<dyn SendErasedWire<'s> + 's>, SendErasedOpenExchange<'s>>,
    ),
>;
impl<'s> SendErasedWire<'s> for Channel {
    fn begin<'a>(self: Box<Self>, _: WireRequest<'a>) -> SendErasedFuture<'a, SendExchange<'s>>
    where
        's: 'a,
        Self: 'a,
    {
        Box::pin(async move {
            Err((
                Box::new(Issue(b"wire")) as SendFault<'s>,
                Returned::Original(self as Box<dyn SendErasedWire<'s> + 's>),
            ))
        })
    }
}
impl<'s> SendErasedLoanSettlement<'s> for Settlement {
    fn settle_loans(&mut self) -> SendErasedFuture<'_, Result<(), SendFault<'s>>> {
        Box::pin(async { Ok(()) })
    }
}

/// Both wire roles admit a boxed author and both settlement calls succeed.
/// ´test:integration:wire-and-settlement-objects´
#[test]
fn wire_and_settlement_objects() -> Result<(), &'static str> {
    let _local: Box<dyn ErasedWire<'_>> = Box::new(Channel);
    let _moving: Box<dyn SendErasedWire<'_>> = Box::new(Channel);
    let mut local: Box<dyn ErasedLoanSettlement<'_>> = Box::new(Settlement);
    let mut moving: Box<dyn SendErasedLoanSettlement<'_>> = Box::new(Settlement);
    assert!(run(local.settle_loans())?.is_ok());
    assert!(travel(moving.settle_loans())?.is_ok());
    Ok(())
}

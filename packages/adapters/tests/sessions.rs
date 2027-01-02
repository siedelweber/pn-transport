//! Closing interfaces of a receiving session and a source (´[DESIGN-sig:operation:erased-adapters]´).

use core::fmt::Display;
use pn_adapters::{
    ByteSourceNext, Closed, ErasedAdapterFailure, ErasedEvidence, ErasedExchangeConsumeClose, ErasedExchangeRetainedClose,
    ErasedExchangeSession, ErasedFuture, ErasedOctets, ErasedResidual, ErasedSourceRetainedClose, ErasedSourceSession,
    ExchangeNext, FramingStatus, SendErasedExchangeConsumeClose, SendErasedExchangeRetainedClose, SendErasedExchangeSession,
    SendErasedFuture, SendErasedOctets, SendErasedSourceRetainedClose, SendErasedSourceSession,
};
use std::task::{Context, Poll, Waker};

fn run<T>(mut call: ErasedFuture<'_, T>) -> Result<T, &'static str> {
    match call.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => Ok(value),
        Poll::Pending => Err("A ready author suspended"),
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

struct Reply;
struct Catalogue;

struct Backing {
    octets: [u8; 2],
    reads: core::cell::Cell<u8>,
}

impl AsRef<[u8]> for Backing {
    fn as_ref(&self) -> &[u8] {
        self.reads.set(1);
        &self.octets
    }
}

/// The backing can move while its read counter stays private to one thread.
/// ´test:integration:mobile-backing-needs-no-sharing´
#[test]
fn mobile_backing_needs_no_sharing() -> Result<(), &'static str> {
    let held = SendErasedOctets::new(Backing {
        octets: [41, 9],
        reads: core::cell::Cell::new(0),
    });
    let bytes = travel(Box::pin(async move { held.as_ref().to_vec() }))?;
    assert_eq!(bytes, [41, 9]);
    Ok(())
}

type Fault<'s> = Box<dyn ErasedAdapterFailure<'s> + 's>;
type Owner<'s> = Box<dyn ErasedResidual + 's>;
type Finish<'s> = Result<Closed<Owner<'s>, ErasedEvidence>, (Fault<'s>, Option<Owner<'s>>)>;
type Exchange<'s> = ExchangeNext<ErasedOctets<'s>, ErasedEvidence, ErasedOctets<'s>>;
type Read<'s> = ByteSourceNext<ErasedOctets<'s>, ErasedEvidence, ErasedOctets<'s>, ErasedOctets<'s>>;

impl<'s> ErasedExchangeSession<'s> for Reply {
    fn phase(&self) -> &(dyn Display + 's) {
        &"last"
    }
    fn progress(&self) -> &(dyn Display + 's) {
        &"one"
    }
    fn next<'a>(&'a mut self) -> ErasedFuture<'a, Result<Exchange<'s>, Fault<'s>>> {
        Box::pin(async {
            Ok(ExchangeNext::Terminal {
                octets: Some(ErasedOctets::new([2_u8])),
                framing: FramingStatus::Complete,
                evidence: ErasedEvidence::new(String::from("reply")),
            })
        })
    }
}
impl<'s> ErasedExchangeConsumeClose<'s> for Reply {
    fn close(self: Box<Self>) -> ErasedFuture<'s, Finish<'s>>
    where
        Self: 's,
    {
        Box::pin(async {
            Ok(Closed {
                owner: None,
                settlement: ErasedEvidence::new(String::from("wire by value")),
            })
        })
    }
}
impl<'s> ErasedExchangeRetainedClose<'s> for Reply {
    fn close_retained(&mut self) -> ErasedFuture<'_, Result<ErasedEvidence, Fault<'s>>> {
        Box::pin(async { Ok(ErasedEvidence::new(String::from("wire in cell"))) })
    }
}
impl<'s> ErasedSourceSession<'s> for Catalogue {
    fn phase(&self) -> &(dyn Display + 's) {
        &"read"
    }
    fn progress(&self) -> &(dyn Display + 's) {
        &"scope"
    }
    fn next<'a>(&'a mut self) -> ErasedFuture<'a, Result<Read<'s>, Fault<'s>>> {
        Box::pin(async {
            Ok(ByteSourceNext::End {
                scope: ErasedOctets::new([4_u8]),
            })
        })
    }
}
impl<'s> ErasedSourceRetainedClose<'s> for Catalogue {
    fn close_retained(&mut self) -> ErasedFuture<'_, Result<ErasedEvidence, Fault<'s>>> {
        Box::pin(async { Ok(ErasedEvidence::new(String::from("source in cell"))) })
    }
}

/// Local exchange and source sessions report distinct close text through their objects.
/// ´test:integration:author-session-results´
#[test]
fn author_session_results() -> Result<(), &'static str> {
    let mut by_value: Box<dyn ErasedExchangeConsumeClose<'_>> = Box::new(Reply);
    let Ok(ExchangeNext::Terminal {
        octets: Some(bytes),
        framing: FramingStatus::Complete,
        evidence,
    }) = run(by_value.next())?
    else {
        return Err("Expected complete reply");
    };
    assert_eq!(bytes.as_ref(), &[2]);
    assert_eq!(evidence.as_ref(), "reply");
    let Ok(closed) = run(by_value.close())? else {
        return Err("Expected consuming close");
    };
    assert!(closed.owner.is_none());
    assert_eq!(closed.settlement.as_ref(), "wire by value");
    let mut in_cell: Box<dyn ErasedExchangeRetainedClose<'_>> = Box::new(Reply);
    let Ok(retained) = run(in_cell.close_retained())? else {
        return Err("Expected retained wire");
    };
    assert_eq!(retained.as_ref(), "wire in cell");
    assert_eq!(in_cell.progress().to_string(), "one");
    let mut source: Box<dyn ErasedSourceRetainedClose<'_>> = Box::new(Catalogue);
    let Ok(ByteSourceNext::End { scope }) = run(source.next())? else {
        return Err("Expected scope");
    };
    assert_eq!(scope.as_ref(), &[4]);
    let Ok(ended) = run(source.close_retained())? else {
        return Err("Expected retained source");
    };
    assert_eq!(ended.as_ref(), "source in cell");
    assert_eq!(source.phase().to_string(), "read");
    Ok(())
}

type SendFault<'s> = Box<dyn ErasedAdapterFailure<'s> + Send + 's>;
type SendOwner<'s> = Box<dyn ErasedResidual + Send + 's>;
type SendFinish<'s> = Result<Closed<SendOwner<'s>, ErasedEvidence>, (SendFault<'s>, Option<SendOwner<'s>>)>;
type SendExchange<'s> = ExchangeNext<SendErasedOctets<'s>, ErasedEvidence, SendErasedOctets<'s>>;
type SendRead<'s> = ByteSourceNext<SendErasedOctets<'s>, ErasedEvidence, SendErasedOctets<'s>, SendErasedOctets<'s>>;

impl<'s> SendErasedExchangeSession<'s> for Reply {
    fn phase(&self) -> &(dyn Display + 's) {
        &"last"
    }
    fn progress(&self) -> &(dyn Display + 's) {
        &"one"
    }
    fn next<'a>(&'a mut self) -> SendErasedFuture<'a, Result<SendExchange<'s>, SendFault<'s>>> {
        Box::pin(async {
            Ok(ExchangeNext::Terminal {
                octets: Some(SendErasedOctets::new([2_u8])),
                framing: FramingStatus::Complete,
                evidence: ErasedEvidence::new(String::from("reply")),
            })
        })
    }
}
impl<'s> SendErasedExchangeConsumeClose<'s> for Reply {
    fn close(self: Box<Self>) -> SendErasedFuture<'s, SendFinish<'s>>
    where
        Self: 's,
    {
        Box::pin(async {
            Ok(Closed {
                owner: None,
                settlement: ErasedEvidence::new(String::from("wire by value")),
            })
        })
    }
}
impl<'s> SendErasedExchangeRetainedClose<'s> for Reply {
    fn close_retained(&mut self) -> SendErasedFuture<'_, Result<ErasedEvidence, SendFault<'s>>> {
        Box::pin(async { Ok(ErasedEvidence::new(String::from("wire in cell"))) })
    }
}
impl<'s> SendErasedSourceSession<'s> for Catalogue {
    fn phase(&self) -> &(dyn Display + 's) {
        &"read"
    }
    fn progress(&self) -> &(dyn Display + 's) {
        &"scope"
    }
    fn next<'a>(&'a mut self) -> SendErasedFuture<'a, Result<SendRead<'s>, SendFault<'s>>> {
        Box::pin(async {
            Ok(ByteSourceNext::End {
                scope: SendErasedOctets::new([4_u8]),
            })
        })
    }
}
impl<'s> SendErasedSourceRetainedClose<'s> for Catalogue {
    fn close_retained(&mut self) -> SendErasedFuture<'_, Result<ErasedEvidence, SendFault<'s>>> {
        Box::pin(async { Ok(ErasedEvidence::new(String::from("source in cell"))) })
    }
}

/// Sendable exchange and source sessions report distinct close text through their objects.
/// ´test:integration:send-author-session-results´
#[test]
fn send_author_session_results() -> Result<(), &'static str> {
    let mut by_value: Box<dyn SendErasedExchangeConsumeClose<'_>> = Box::new(Reply);
    let Ok(ExchangeNext::Terminal {
        octets: Some(bytes),
        framing: FramingStatus::Complete,
        evidence,
    }) = travel(by_value.next())?
    else {
        return Err("Expected complete reply");
    };
    assert_eq!(bytes.as_ref(), &[2]);
    assert_eq!(evidence.as_ref(), "reply");
    let Ok(closed) = travel(by_value.close())? else {
        return Err("Expected consuming close");
    };
    assert!(closed.owner.is_none());
    assert_eq!(closed.settlement.as_ref(), "wire by value");
    let mut in_cell: Box<dyn SendErasedExchangeRetainedClose<'_>> = Box::new(Reply);
    let Ok(retained) = travel(in_cell.close_retained())? else {
        return Err("Expected retained wire");
    };
    assert_eq!(retained.as_ref(), "wire in cell");
    assert_eq!(in_cell.progress().to_string(), "one");
    let mut source: Box<dyn SendErasedSourceRetainedClose<'_>> = Box::new(Catalogue);
    let Ok(ByteSourceNext::End { scope }) = travel(source.next())? else {
        return Err("Expected scope");
    };
    assert_eq!(scope.as_ref(), &[4]);
    let Ok(ended) = travel(source.close_retained())? else {
        return Err("Expected retained source");
    };
    assert_eq!(ended.as_ref(), "source in cell");
    assert_eq!(source.phase().to_string(), "read");
    Ok(())
}

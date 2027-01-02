//! Terminal observations and independent causes (´[DESIGN-def:operation:attempt]´).

/// The terminal observation, including cancellation without an outcome
/// (´[DESIGN-def:operation:attempt]´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Ending {
    /// The operation has an outcome.
    Outcome(Outcome),
    /// Cancellation was observed before any outcome took precedence (´[DESIGN-dec:operation:cancellation]´).
    UnfinishedCancellationObserved,
}

/// The three outcomes of a question
/// (´[DESIGN-def:operation:attempt]´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    /// Work ended and the account settled. This outcome certifies no truth.
    Finished,
    /// An allowance comparison failed, also where only a deduction remained (´[DESIGN-def:operation:observations]´).
    Exhausted,
    /// An independent event stopped work.
    Stopped(StopCause),
}

/// An independent event, apart from its phase, subject and detail
/// (´[DESIGN-def:operation:independent-stop]´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StopCause {
    /// An adapter returned a failure.
    AdapterFailure {
        /// The kind of adapter that returned the failure.
        adapter: AdapterKind,
        /// The call that returned the failure.
        call: AdapterCall,
    },
    /// A supplier violated its admitted work contract.
    SupplierViolation,
    /// The request determined refusal before any allocation was tried.
    RequestRefusal,
}

/// The kind of adapter that returned a failure
/// (´[DESIGN-def:operation:independent-stop]´).
///
/// A match needs a fallback for additional alternatives
/// (´[DESIGN-dec:compatibility:public-further-alternatives]´).
///
/// ```
/// use pn_operation_account::*;
/// fn known(value: AdapterKind) -> bool {
///     match value {
///         AdapterKind::Source => true,
///         AdapterKind::Sink => true,
///         AdapterKind::Wire => true,
///         _ => false,
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_operation_account::*;
/// fn known(value: AdapterKind) -> bool {
///     match value {
///         AdapterKind::Source => true,
///         AdapterKind::Sink => true,
///         AdapterKind::Wire => true,
///     }
/// }
/// ```
///
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum AdapterKind {
    /// The source.
    Source,
    /// The sink.
    Sink,
    /// The wire.
    Wire,
}

/// The call that returned an adapter failure
/// (´[DESIGN-def:operation:independent-stop]´).
///
/// A match needs a fallback for additional alternatives
/// (´[DESIGN-dec:compatibility:public-further-alternatives]´).
///
/// ```
/// use pn_operation_account::*;
/// fn known(value: AdapterCall) -> bool {
///     match value {
///         AdapterCall::Begin => true,
///         AdapterCall::Next => true,
///         AdapterCall::Append => true,
///         AdapterCall::Flush => true,
///         AdapterCall::Finish => true,
///         AdapterCall::SettleLoans => true,
///         AdapterCall::Close => true,
///         _ => false,
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_operation_account::*;
/// fn known(value: AdapterCall) -> bool {
///     match value {
///         AdapterCall::Begin => true,
///         AdapterCall::Next => true,
///         AdapterCall::Append => true,
///         AdapterCall::Flush => true,
///         AdapterCall::Finish => true,
///         AdapterCall::SettleLoans => true,
///         AdapterCall::Close => true,
///     }
/// }
/// ```
///
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum AdapterCall {
    /// The `begin` call.
    Begin,
    /// The `next` call.
    Next,
    /// The `append` call.
    Append,
    /// The `flush` call.
    Flush,
    /// The `finish` call.
    Finish,
    /// The `settle_loans` call.
    SettleLoans,
    /// The `close` or `close_retained` call (´[DESIGN-sig:operation:adapter-returns]´).
    Close,
}

//! Accounted predicate, prefix, and complete-slice membership call carriers.
//!
//! The evaluator and selected-registry bindings join this boundary when their
//! document providers are available.

use pn_cbor_serde::account::{
    ActionEnd, AtomicCall, AtomicResource, AtomicSignalFailure, ClosingLease, Count, HostResourceFailure, Lane, Permit,
    PrimitiveCost, Stop,
};

/// The selected cost admission, separate from a semantic extension identity.
#[derive(Debug)]
pub struct AdmissionId<'a> {
    /// Exact selected cost-admission identifier.
    pub identifier: &'a str,
    /// Selected cost-admission edition.
    pub edition: u64,
}

/// How one admitted call advances.
#[derive(Debug)]
pub enum ExecutionForm {
    /// A succession of individually quoted primitives.
    Incremental,
    /// One call quote with a complete ordered resource roster.
    Atomic,
}

/// An exact local ASCII role/action admission key.
#[derive(Debug)]
pub struct OperationId<'a> {
    /// The role/action octets, without a semantic edition.
    pub key: &'a str,
}

/// Presence and compatibility of one admission field.
#[derive(Debug)]
pub enum AdmissionTag {
    /// Required evidence is absent.
    Missing,
    /// Required evidence is present and compatible.
    Compatible,
    /// Present evidence cannot supply the requested contract.
    Incompatible,
}

/// The eight admission fields in their prescribed inspection order.
#[derive(Debug)]
pub struct AdmissionTags {
    /// Semantic domain evidence.
    pub semantic_domain: AdmissionTag,
    /// Selected cost identity evidence.
    pub selected_cost_identity: AdmissionTag,
    /// Supported-operation evidence.
    pub supported_operation: AdmissionTag,
    /// Quote evidence.
    pub quote: AdmissionTag,
    /// Finite-work evidence.
    pub finite_work: AdmissionTag,
    /// Resource-roster evidence.
    pub resource_roster: AdmissionTag,
    /// Close-contract evidence.
    pub close_contract: AdmissionTag,
    /// Evidence-class binding.
    pub evidence_class: AdmissionTag,
}

/// An exact prefix magnitude and the number of source octets it consumed.
#[derive(Debug)]
pub struct PrefixResult {
    /// Decoded nonnegative magnitude.
    pub magnitude: Count,
    /// Consumed source-octet count.
    pub consumed: Count,
}

/// An incremental call's next state or completed result.
#[derive(Debug)]
pub enum Progress<T, S> {
    /// The call owns state for a later admitted advance.
    More(S),
    /// The call has completed with this result.
    Ready(T),
}

/// One work-only atomic call quote and its complete ordered resource roster.
#[derive(Debug)]
pub struct AtomicQuote {
    /// Call cost, with zero request dimensions.
    pub call: PrimitiveCost,
    /// The logical resources required before the call enters.
    pub workspace: Vec<AtomicResource>,
}

/// A typed evaluator-call refusal or operational ending.
#[derive(Debug)]
pub enum CallFailure<'account> {
    /// The account's borrowed first operational cause.
    Operation(Stop<'account>),
    /// The requested capability cannot be supplied.
    Unsupported {
        /// Identified capability, if one was named.
        capability: Option<&'static str>,
    },
    /// Required admission evidence is absent.
    EvidenceUnavailable,
    /// A supplier exceeded its admitted contract.
    AdapterContractViolation,
    /// The supplied literal configuration is invalid.
    InvalidContract,
    /// The input spelling is malformed.
    Malformed,
    /// A complete input is outside the required operand form.
    OperandNonconforming,
    /// An admitted action reached its finite ending.
    ActionEnded(ActionEnd),
    /// Physical backing or another host resource failed.
    HostResourceFailure(HostResourceFailure),
    /// An atomic workspace signal was invalid.
    AtomicSignalFailure(AtomicSignalFailure),
}

/// A failed start's cause with the caller's close lease and any enlargement it admitted.
#[derive(Debug)]
pub struct StartFailure<'account> {
    /// The first refusal from the attempted start.
    pub cause: CallFailure<'account>,
    /// The close authority returned to the caller.
    pub close: ClosingLease<'account>,
}

/// One invocation's owned state, borrowing only its evaluator, checked operands, and lane.
pub trait ConstraintContinuation<'account, T> {
    /// Quote the next incremental primitive before advancing.
    ///
    /// # Errors
    /// Returns the original operational or admission refusal.
    fn quote_next(&self, account: &Lane<'account>) -> Result<PrimitiveCost, CallFailure<'account>>;

    /// Advance once with an already admitted incremental permit.
    ///
    /// # Errors
    /// Returns the original operational or admission refusal.
    fn advance(&mut self, account: &Lane<'account>, permit: Permit<'account>) -> Result<Progress<T, ()>, CallFailure<'account>>;

    /// Acquire the requested atomic workspace position in roster order.
    ///
    /// # Errors
    /// Returns the original backing or admission refusal.
    fn acquire(&mut self, account: &Lane<'account>, position: usize) -> Result<(), CallFailure<'account>>;

    /// Perform one atomic call after the complete roster has been acquired.
    ///
    /// # Errors
    /// Returns the original operational or admission refusal.
    fn call(&mut self, account: &Lane<'account>, entered: &AtomicCall<'_, 'account>) -> Result<T, CallFailure<'account>>;

    /// Settle the invocation's prepaid close obligation.
    ///
    /// # Errors
    /// Returns the original closing cause while the invocation remains owned.
    fn close(&mut self, account: &Lane<'account>) -> Result<(), CallFailure<'account>>;
}

// dec:adapters:predicate-guide-operation-keys fixes these role actions.
// The full allowed-key vocabulary belongs to dec:adapters:admission-check.
// Justified: The regex keys wait for the retained regex plan of sig:adapters:predicate-guide-regex, which requires all four.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "sig:adapters:predicate-guide-regex: a retained regex plan requires all four regex keys"
    )
)]
pub(crate) const REGEX_ACTIONS: [OperationId<'static>; 4] = [
    OperationId { key: "regex/compile" },
    OperationId { key: "regex/full-match" },
    OperationId { key: "regex/quote" },
    OperationId { key: "regex/close" },
];

// Justified: The predicate keys wait for the role-key checks of alg:adapters:predicate-guide-prepare and the driver.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "alg:adapters:predicate-guide-prepare and sig:adapters:predicate-guide-driver check these keys"
    )
)]
pub(crate) const PREDICATE_ACTIONS: [OperationId<'static>; 4] = [
    OperationId {
        key: "predicate/prepare",
    },
    OperationId {
        key: "predicate/evaluate",
    },
    OperationId { key: "predicate/quote" },
    OperationId { key: "predicate/close" },
];

// Justified: The prefix keys wait for the role-key checks of alg:adapters:predicate-guide-prepare and the driver.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "alg:adapters:predicate-guide-prepare and sig:adapters:predicate-guide-driver check these keys"
    )
)]
pub(crate) const PREFIX_ACTIONS: [OperationId<'static>; 4] = [
    OperationId { key: "prefix/prepare" },
    OperationId { key: "prefix/decode" },
    OperationId { key: "prefix/quote" },
    OperationId { key: "prefix/close" },
];

// Justified: The membership keys wait for the role-key checks of alg:adapters:predicate-guide-prepare and the driver.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "alg:adapters:predicate-guide-prepare and sig:adapters:predicate-guide-driver check these keys"
    )
)]
pub(crate) const MEMBERSHIP_ACTIONS: [OperationId<'static>; 4] = [
    OperationId {
        key: "membership/prepare",
    },
    OperationId { key: "membership/check" },
    OperationId { key: "membership/quote" },
    OperationId { key: "membership/close" },
];

#[cfg(test)]
mod tests {
    use super::{MEMBERSHIP_ACTIONS, PREDICATE_ACTIONS, PREFIX_ACTIONS, REGEX_ACTIONS};

    /// ´test:unit:role-actions-follow-required-check-order´
    #[test]
    fn role_actions_follow_required_check_order() {
        assert_eq!(
            REGEX_ACTIONS.map(|operation| operation.key),
            ["regex/compile", "regex/full-match", "regex/quote", "regex/close",]
        );
        assert_eq!(
            PREDICATE_ACTIONS.map(|operation| operation.key),
            [
                "predicate/prepare",
                "predicate/evaluate",
                "predicate/quote",
                "predicate/close",
            ]
        );
        assert_eq!(
            PREFIX_ACTIONS.map(|operation| operation.key),
            ["prefix/prepare", "prefix/decode", "prefix/quote", "prefix/close",]
        );
        assert_eq!(
            MEMBERSHIP_ACTIONS.map(|operation| operation.key),
            [
                "membership/prepare",
                "membership/check",
                "membership/quote",
                "membership/close",
            ]
        );
    }

    /// ´test:unit:declared-role-keys-have-literal-lexicographic-order´
    #[test]
    fn declared_role_keys_have_literal_lexicographic_order() {
        let mut keys: Vec<_> = MEMBERSHIP_ACTIONS
            .iter()
            .chain(PREDICATE_ACTIONS.iter())
            .chain(PREFIX_ACTIONS.iter())
            .chain(REGEX_ACTIONS.iter())
            .map(|operation| operation.key)
            .collect();
        keys.sort_unstable_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
        assert_eq!(
            keys,
            [
                "membership/check",
                "membership/close",
                "membership/prepare",
                "membership/quote",
                "predicate/close",
                "predicate/evaluate",
                "predicate/prepare",
                "predicate/quote",
                "prefix/close",
                "prefix/decode",
                "prefix/prepare",
                "prefix/quote",
                "regex/close",
                "regex/compile",
                "regex/full-match",
                "regex/quote",
            ]
        );
    }
}

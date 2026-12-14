//! Development-only reservation controls for canonical encoding tests.

use std::cell::{Cell, RefCell};
#[cfg(feature = "test-support")]
mod account_recorder {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use crate::account::{AccountView, AllocationObserver, Allowance, Context, Lane, OperationFailure, Usage};

    /// One owner-local account or allocation boundary.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Site {
        /// Boundary owner.
        pub owner: &'static str,
        /// Operation at that owner.
        pub operation: &'static str,
        /// Point within the operation.
        pub point: &'static str,
    }

    /// One observed boundary transition.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Event {
        /// Actual boundary identity.
        pub site: Site,
        /// One-based occurrence at this site.
        pub ordinal: u64,
        /// Transition kind.
        pub kind: EventKind,
    }

    /// The account recorder's transition vocabulary.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum EventKind {
        AdmissionRequested,
        Admitted,
        ActionStarted,
        ActionCompleted,
        ActionFailed,
        HoldCreated,
        HoldSettled,
        HoldReleased,
        RefusalLatched,
        Poll,
        Wake,
        Cancel,
        Close,
        Drop,
    }

    /// A setup or observation refusal, separate from a productive stop.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum SetupFailureKind {
        InvalidPlan,
        HookBusy,
        TraceUnavailable,
        HostResourceFailure,
        UnsupportedState,
    }

    /// Static diagnostic for a refused recorder operation.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct SetupFailure {
        pub kind: SetupFailureKind,
        pub site: Site,
        pub reason: &'static str,
    }

    const RECORDER_SITE: Site = Site {
        owner: "pn-cbor-serde",
        operation: "account-recorder",
        point: "setup",
    };

    fn setup(kind: SetupFailureKind, site: Site, reason: &'static str) -> SetupFailure {
        SetupFailure { kind, site, reason }
    }

    /// An owned account observation; wide values are copied fallibly.
    #[derive(Debug, Eq, PartialEq)]
    pub struct Snapshot {
        pub usage: Usage,
        pub allowance: Option<Allowance>,
        pub failure: Option<OperationFailure>,
        pub close_failure: Option<OperationFailure>,
        pub report_failure: Option<OperationFailure>,
        pub closed: bool,
    }

    impl From<AccountView> for Snapshot {
        fn from(view: AccountView) -> Self {
            Self {
                usage: view.usage,
                allowance: view.allowance,
                failure: view.failure,
                close_failure: view.close_failure,
                report_failure: view.report_failure,
                closed: view.closed,
            }
        }
    }

    #[derive(Clone, Copy, Debug)]
    struct Attempt {
        site: Site,
        ordinal: u64,
    }

    #[derive(Debug)]
    struct RecorderState {
        events: Vec<Event>,
        attempts: Vec<Attempt>,
        account_attempts: Vec<Attempt>,
        view: Option<AccountView>,
        annotation: Option<(&'static str, &'static str)>,
        selected: Option<Attempt>,
        installed: bool,
        incomplete: bool,
    }

    #[derive(Debug)]
    struct Recorder {
        state: RefCell<RecorderState>,
        lost: Cell<bool>,
    }

    impl Recorder {
        fn record_request(&self, site: Site) -> Option<u64> {
            self.with_state(|state| {
                let ordinal = state
                    .attempts
                    .iter()
                    .rev()
                    .find(|attempt| attempt.site == site)
                    .map_or(Some(1), |last| last.ordinal.checked_add(1));
                let Some(ordinal) = ordinal else {
                    state.incomplete = true;
                    return None;
                };
                if state.attempts.len() == state.attempts.capacity() {
                    state.incomplete = true;
                    return None;
                }
                state.attempts.push(Attempt { site, ordinal });
                let ticket = u64::try_from(state.attempts.len()).ok();
                Self::push(
                    state,
                    Event {
                        site,
                        ordinal,
                        kind: EventKind::AdmissionRequested,
                    },
                );
                ticket
            })
            .flatten()
        }

        fn with_state<T>(&self, action: impl FnOnce(&mut RecorderState) -> T) -> Option<T> {
            let Ok(mut state) = self.state.try_borrow_mut() else {
                self.lost.set(true);
                return None;
            };
            Some(action(&mut state))
        }

        fn push(state: &mut RecorderState, event: Event) {
            if state.events.len() == state.events.capacity() {
                state.incomplete = true;
            } else {
                state.events.push(event);
            }
        }

        fn event(&self, ticket: Option<u64>, kind: EventKind) {
            let _ = self.with_state(|state| {
                let Some(index) = ticket
                    .and_then(|number| number.checked_sub(1))
                    .and_then(|number| usize::try_from(number).ok())
                else {
                    state.incomplete = true;
                    return;
                };
                let Some(attempt) = state.attempts.get(index).copied() else {
                    state.incomplete = true;
                    return;
                };
                Self::push(
                    state,
                    Event {
                        site: attempt.site,
                        ordinal: attempt.ordinal,
                        kind,
                    },
                );
            });
        }

        fn account_event(&self, ticket: Option<u64>, kind: EventKind) {
            let _ = self.with_state(|state| {
                let Some(index) = ticket
                    .and_then(|number| number.checked_sub(1))
                    .and_then(|number| usize::try_from(number).ok())
                else {
                    state.incomplete = true;
                    return;
                };
                let Some(attempt) = state.account_attempts.get(index).copied() else {
                    state.incomplete = true;
                    return;
                };
                Self::push(
                    state,
                    Event {
                        site: attempt.site,
                        ordinal: attempt.ordinal,
                        kind,
                    },
                );
            });
        }

        fn available(&self) -> Result<(), SetupFailure> {
            let state = self
                .state
                .try_borrow()
                .map_err(|_| setup(SetupFailureKind::HookBusy, RECORDER_SITE, "recorder store is borrowed"))?;
            if self.lost.get() || state.incomplete {
                return Err(setup(
                    SetupFailureKind::TraceUnavailable,
                    RECORDER_SITE,
                    "account trace is incomplete",
                ));
            }
            Ok(())
        }
    }

    impl AllocationObserver for Recorder {
        fn observe(&self, view: Result<AccountView, crate::account::HostResourceFailure>) {
            let _ = self.with_state(|state| match view {
                Ok(view) => state.view = Some(view),
                Err(_) => state.incomplete = true,
            });
        }

        fn account_requested(&self, phase: &'static str) -> Option<u64> {
            self.with_state(|state| {
                let site = Site {
                    owner: "pn-cbor-serde",
                    operation: phase,
                    point: "account",
                };
                let ordinal = state
                    .account_attempts
                    .iter()
                    .rev()
                    .find(|attempt| attempt.site == site)
                    .map_or(Some(1), |last| last.ordinal.checked_add(1));
                let Some(ordinal) = ordinal else {
                    state.incomplete = true;
                    return None;
                };
                if state.account_attempts.len() == state.account_attempts.capacity() {
                    state.incomplete = true;
                    return None;
                }
                state.account_attempts.push(Attempt { site, ordinal });
                let ticket = u64::try_from(state.account_attempts.len()).ok();
                Self::push(
                    state,
                    Event {
                        site,
                        ordinal,
                        kind: EventKind::AdmissionRequested,
                    },
                );
                ticket
            })
            .flatten()
        }

        fn account_admitted(&self, ticket: Option<u64>) {
            self.account_event(ticket, EventKind::Admitted);
        }

        fn account_started(&self, ticket: Option<u64>) {
            self.account_event(ticket, EventKind::ActionStarted);
        }

        fn account_refused(&self, ticket: Option<u64>) {
            self.account_event(ticket, EventKind::RefusalLatched);
        }

        fn account_hold(&self, ticket: Option<u64>) {
            self.account_event(ticket, EventKind::HoldCreated);
        }

        fn account_released(&self, ticket: Option<u64>) {
            self.account_event(ticket, EventKind::HoldReleased);
        }

        fn account_settled(&self, ticket: Option<u64>) {
            self.account_event(ticket, EventKind::HoldSettled);
        }

        fn account_closed(&self, ticket: Option<u64>) {
            self.account_event(ticket, EventKind::Close);
        }

        fn account_dropped(&self, ticket: Option<u64>) {
            self.account_event(ticket, EventKind::Drop);
        }

        fn requested(&self, point: &'static str) -> Option<u64> {
            let (owner, operation) = self
                .with_state(|state| {
                    if let Some(annotation) = state.annotation {
                        Some(annotation)
                    } else {
                        state.incomplete = true;
                        None
                    }
                })
                .flatten()?;
            self.record_request(Site { owner, operation, point })
        }

        fn internal_requested(&self, phase: &'static str, point: &'static str) -> Option<u64> {
            self.record_request(Site {
                owner: "pn-cbor-serde",
                operation: phase,
                point,
            })
        }

        fn admitted(&self, ticket: Option<u64>) {
            self.event(ticket, EventKind::Admitted);
        }

        fn started(&self, ticket: Option<u64>) -> bool {
            self.event(ticket, EventKind::ActionStarted);
            self.with_state(|state| {
                let Some(index) = ticket
                    .and_then(|number| number.checked_sub(1))
                    .and_then(|number| usize::try_from(number).ok())
                else {
                    state.incomplete = true;
                    return false;
                };
                state.attempts.get(index).is_some_and(|attempt| {
                    state
                        .selected
                        .is_some_and(|selected| selected.site == attempt.site && selected.ordinal == attempt.ordinal)
                })
            })
            .unwrap_or(false)
        }

        fn completed(&self, ticket: Option<u64>) {
            self.event(ticket, EventKind::ActionCompleted);
        }

        fn failed(&self, ticket: Option<u64>) {
            self.event(ticket, EventKind::ActionFailed);
        }

        fn refused(&self, ticket: Option<u64>) {
            self.event(ticket, EventKind::RefusalLatched);
        }

        fn take_annotation(&self) -> Option<(&'static str, &'static str)> {
            self.with_state(|state| state.annotation.take()).flatten()
        }

        fn restore_annotation(&self, annotation: Option<(&'static str, &'static str)>) {
            let _ = self.with_state(|state| state.annotation = annotation);
        }
    }

    /// An owned handle to complete account observations.
    #[derive(Debug)]
    pub struct AccountProbe {
        recorder: Rc<Recorder>,
    }

    impl AccountProbe {
        /// Attach before the context is moved into its lane owner.
        ///
        /// # Errors
        /// Returns setup failure if storage cannot be prepared or another recorder is attached.
        pub fn attach(context: &mut Context, event_capacity: usize) -> Result<Self, SetupFailure> {
            let mut events = Vec::new();
            let mut attempts = Vec::new();
            let mut account_attempts = Vec::new();
            events
                .try_reserve_exact(event_capacity)
                .map_err(|_| setup(SetupFailureKind::HostResourceFailure, RECORDER_SITE, "event backing"))?;
            attempts
                .try_reserve_exact(event_capacity)
                .map_err(|_| setup(SetupFailureKind::HostResourceFailure, RECORDER_SITE, "attempt backing"))?;
            account_attempts.try_reserve_exact(event_capacity).map_err(|_| {
                setup(
                    SetupFailureKind::HostResourceFailure,
                    RECORDER_SITE,
                    "account attempt backing",
                )
            })?;
            let recorder = Rc::new(Recorder {
                state: RefCell::new(RecorderState {
                    events,
                    attempts,
                    account_attempts,
                    view: None,
                    annotation: None,
                    selected: None,
                    installed: false,
                    incomplete: false,
                }),
                lost: Cell::new(false),
            });
            let observer: Rc<dyn AllocationObserver> = Rc::clone(&recorder) as Rc<dyn AllocationObserver>;
            if !context.attach_observer(observer) {
                return Err(setup(SetupFailureKind::HookBusy, RECORDER_SITE, "recorder already attached"));
            }
            Ok(Self { recorder })
        }

        /// Copy the most recent account state, including after close.
        ///
        /// # Errors
        /// Returns setup failure on lost observation, a store conflict or failed wide copy.
        pub fn snapshot(&self) -> Result<Snapshot, SetupFailure> {
            self.recorder.available()?;
            let state = self
                .recorder
                .state
                .try_borrow()
                .map_err(|_| setup(SetupFailureKind::HookBusy, RECORDER_SITE, "recorder store is borrowed"))?;
            let view = state
                .view
                .as_ref()
                .ok_or_else(|| setup(SetupFailureKind::TraceUnavailable, RECORDER_SITE, "account state missing"))?;
            view.try_copy()
                .map(Snapshot::from)
                .map_err(|_| setup(SetupFailureKind::HostResourceFailure, RECORDER_SITE, "snapshot backing"))
        }

        /// Copy all retained events.
        ///
        /// # Errors
        /// Returns setup failure on lost or incomplete evidence or failed copy backing.
        pub fn events(&self) -> Result<Vec<Event>, SetupFailure> {
            self.recorder.available()?;
            let state = self
                .recorder
                .state
                .try_borrow()
                .map_err(|_| setup(SetupFailureKind::HookBusy, RECORDER_SITE, "recorder store is borrowed"))?;
            let mut copy = Vec::new();
            copy.try_reserve_exact(state.events.len())
                .map_err(|_| setup(SetupFailureKind::HostResourceFailure, RECORDER_SITE, "event copy backing"))?;
            copy.extend_from_slice(&state.events);
            Ok(copy)
        }

        /// An owned trace handle sharing this scenario's store.
        #[must_use]
        pub fn trace(&self) -> Trace {
            Trace {
                recorder: Rc::clone(&self.recorder),
            }
        }
    }

    /// One scenario's shared event store.
    #[derive(Debug)]
    pub struct Trace {
        recorder: Rc<Recorder>,
    }

    impl Trace {
        /// Copy all scenario events.
        ///
        /// # Errors
        /// Returns the same incomplete-evidence refusal as its probe.
        pub fn events(&self) -> Result<Vec<Event>, SetupFailure> {
            AccountProbe {
                recorder: Rc::clone(&self.recorder),
            }
            .events()
        }
    }

    /// One selected real host request refusal.
    #[derive(Debug, Default)]
    pub struct AllocationPlan {
        selected: Option<Attempt>,
    }

    impl AllocationPlan {
        #[must_use]
        pub fn new() -> Self {
            Self::default()
        }

        /// Select one site occurrence after a real request starts.
        ///
        /// # Errors
        /// Returns `InvalidPlan` for a zero ordinal or a second selection.
        pub fn fail_at(&mut self, site: Site, ordinal: u64) -> Result<(), SetupFailure> {
            if ordinal == 0 || self.selected.is_some() {
                return Err(setup(
                    SetupFailureKind::InvalidPlan,
                    site,
                    "one positive occurrence is required",
                ));
            }
            self.selected = Some(Attempt { site, ordinal });
            Ok(())
        }

        /// Install this fault plan for the probe's current scenario.
        ///
        /// # Errors
        /// Returns `HookBusy` for an overlapping installation.
        pub fn install<'a>(&'a self, probe: &mut AccountProbe) -> Result<AllocationScope<'a>, SetupFailure> {
            probe.recorder.available()?;
            let mut state = probe
                .recorder
                .state
                .try_borrow_mut()
                .map_err(|_| setup(SetupFailureKind::HookBusy, RECORDER_SITE, "recorder store is borrowed"))?;
            if state.installed {
                return Err(setup(SetupFailureKind::HookBusy, RECORDER_SITE, "plan already installed"));
            }
            if state.view.as_ref().is_none_or(|view| view.closed) {
                return Err(setup(SetupFailureKind::UnsupportedState, RECORDER_SITE, "account is closed"));
            }
            let prior = state.selected;
            state.selected = self.selected;
            state.installed = true;
            Ok(AllocationScope {
                recorder: Rc::clone(&probe.recorder),
                prior,
                _plan: self,
            })
        }
    }

    /// Restores the preceding plan on every exit.
    #[derive(Debug)]
    pub struct AllocationScope<'a> {
        recorder: Rc<Recorder>,
        prior: Option<Attempt>,
        _plan: &'a AllocationPlan,
    }

    impl Drop for AllocationScope<'_> {
        fn drop(&mut self) {
            let _ = self.recorder.with_state(|state| {
                state.selected = self.prior;
                state.installed = false;
            });
        }
    }

    #[derive(Debug)]
    struct AnnotationScope {
        recorder: Rc<Recorder>,
        prior: Option<(&'static str, &'static str)>,
    }

    impl Drop for AnnotationScope {
        fn drop(&mut self) {
            let _ = self.recorder.with_state(|state| state.annotation = self.prior);
        }
    }

    /// Annotate actual caller-owned allocation boundaries within one product call.
    ///
    /// # Errors
    /// Returns setup failure before invoking `action` for a foreign or closed account,
    /// a busy store or incomplete evidence.
    pub fn with_allocation_site<'a, T>(
        probe: &AccountProbe,
        account: &Lane<'a>,
        owner: &'static str,
        operation: &'static str,
        action: impl FnOnce(&Lane<'a>) -> T,
    ) -> Result<T, SetupFailure> {
        let observer: Rc<dyn AllocationObserver> = Rc::clone(&probe.recorder) as Rc<dyn AllocationObserver>;
        if !account.has_observer(&observer) {
            return Err(setup(SetupFailureKind::UnsupportedState, RECORDER_SITE, "foreign account"));
        }
        probe.recorder.available()?;
        let prior = {
            let mut state = probe
                .recorder
                .state
                .try_borrow_mut()
                .map_err(|_| setup(SetupFailureKind::HookBusy, RECORDER_SITE, "recorder store is borrowed"))?;
            if state.view.as_ref().is_none_or(|view| view.closed) {
                return Err(setup(SetupFailureKind::UnsupportedState, RECORDER_SITE, "account is closed"));
            }
            state.annotation.replace((owner, operation))
        };
        let _scope = AnnotationScope {
            recorder: Rc::clone(&probe.recorder),
            prior,
        };
        Ok(action(account))
    }

    #[cfg(test)]
    mod account_recorder_tests {
        use super::{AccountProbe, AllocationPlan, EventKind, SetupFailureKind, Site, with_allocation_site};
        use crate::account::{
            Allowance, Count, Counters, HostResourceFailure, LaneAccount, PrimitiveCost, begin, request_allocation,
        };

        /// ´test:unit:recorder-retains-close-and-unsettled-drop-events´
        #[test]
        fn recorder_retains_close_and_unsettled_drop_events() -> Result<(), &'static str> {
            let mut context = begin(Some(Allowance::Unbounded));
            let probe = AccountProbe::attach(&mut context, 16).map_err(|_| "attach")?;
            let mut owner = LaneAccount::new(context);
            {
                let lane = owner.root().ok_or("root")?;
                let mut lease = lane
                    .hold_close(
                        "release",
                        Counters {
                            work: Count::from_u64(32),
                            ..Counters::zero()
                        },
                    )
                    .map_err(|_| "hold")?;
                lease.record_release(None).map_err(|_| "release")?;
                lease.try_close().map_err(|_| "settlement")?;
                let kinds: Vec<_> = probe.events().map_err(|_| "events")?.iter().map(|event| event.kind).collect();
                assert_eq!(
                    kinds,
                    vec![
                        EventKind::AdmissionRequested,
                        EventKind::Admitted,
                        EventKind::HoldCreated,
                        EventKind::Close,
                        EventKind::HoldSettled,
                    ]
                );
            }
            let _report = owner.finish();

            let mut context = begin(Some(Allowance::Unbounded));
            let probe = AccountProbe::attach(&mut context, 16).map_err(|_| "attach")?;
            let mut owner = LaneAccount::new(context);
            {
                let lane = owner.root().ok_or("root")?;
                let lease = lane.hold_close("abandon", Counters::zero()).map_err(|_| "hold")?;
                drop(lease);
                assert_eq!(
                    probe.events().map_err(|_| "events")?.last().ok_or("drop event")?.kind,
                    EventKind::Drop
                );
                assert!(probe.snapshot().map_err(|_| "snapshot")?.close_failure.is_some());
            }
            let _report = owner.finish();
            Ok(())
        }

        /// ´test:unit:recorder-structural-event-is-516-work´
        #[test]
        fn recorder_structural_event_is_516_work() -> Result<(), &'static str> {
            let mut context = begin(Some(Allowance::Unbounded));
            let probe = AccountProbe::attach(&mut context, 16).map_err(|_| "attach")?;
            let mut owner = LaneAccount::new(context);
            {
                let lane = owner.root().ok_or("root")?;
                let cost = PrimitiveCost {
                    work: Count::from_u64(4),
                    resolver_calls: Count::zero(),
                    allocation_request_bytes: Count::zero(),
                    storage_reservation_bytes: Count::zero(),
                    proposed_depth: Count::zero(),
                };
                lane.admit("structural", cost)
                    .map_err(|_| "admit")?
                    .start()
                    .map_err(|_| "start")?;
                assert_eq!(
                    probe.snapshot().map_err(|_| "snapshot")?.usage.spent_or_peak.work,
                    Count::from_u64(516)
                );
                let events = probe.events().map_err(|_| "events")?;
                assert_eq!(
                    events.iter().map(|event| event.kind).collect::<Vec<_>>(),
                    vec![EventKind::AdmissionRequested, EventKind::Admitted, EventKind::ActionStarted,]
                );
                assert!(
                    events
                        .iter()
                        .all(|event| event.ordinal == 1 && event.site.operation == "structural")
                );
            }
            let _report = owner.finish();
            Ok(())
        }

        /// ´test:unit:recorder-retains-closed-snapshot-and-owned-events´
        #[test]
        fn recorder_retains_closed_snapshot_and_owned_events() -> Result<(), &'static str> {
            let mut context = begin(Some(Allowance::Unbounded));
            let probe = AccountProbe::attach(&mut context, 16).map_err(|_| "attach")?;
            let mut owner = LaneAccount::new(context);
            {
                let lane = owner.root().ok_or("root")?;
                let first = with_allocation_site(&probe, &lane, "test", "read", |selected| {
                    request_allocation(selected, "read", "buffer", Count::from_u64(3), || {
                        Ok::<_, HostResourceFailure>(7)
                    })
                })
                .map_err(|_| "scope")?
                .map_err(|_| "allocation")?;
                assert_eq!(first, 7);
                let earlier = probe.events().map_err(|_| "events")?;
                assert_eq!(earlier.len(), 4);
                assert_eq!(earlier.first().ok_or("first event")?.kind, EventKind::AdmissionRequested);
                assert_eq!(earlier.last().ok_or("last event")?.kind, EventKind::ActionCompleted);
                assert_eq!(
                    probe.snapshot().map_err(|_| "snapshot")?.usage.spent_or_peak.work,
                    Count::from_u64(544)
                );
                let second = with_allocation_site(&probe, &lane, "test", "read", |selected| {
                    request_allocation(selected, "read", "buffer", Count::from_u64(2), || {
                        Ok::<_, HostResourceFailure>(9)
                    })
                })
                .map_err(|_| "scope")?
                .map_err(|_| "allocation")?;
                assert_eq!(second, 9);
                assert_eq!(earlier.len(), 4);
                let later = probe.events().map_err(|_| "events")?;
                assert_eq!(later.len(), 8);
                assert_eq!(later.get(4).ok_or("second event")?.ordinal, 2);
            }
            let _report = owner.finish();
            assert!(probe.snapshot().map_err(|_| "closed snapshot")?.closed);
            assert_eq!(probe.events().map_err(|_| "closed events")?.len(), 8);
            Ok(())
        }

        /// ´test:unit:recorder-fault-follows-start-and-keeps-account-charge´
        #[test]
        fn recorder_fault_follows_start_and_keeps_account_charge() -> Result<(), &'static str> {
            let mut context = begin(Some(Allowance::Unbounded));
            let mut probe = AccountProbe::attach(&mut context, 16).map_err(|_| "attach")?;
            let mut plan = AllocationPlan::new();
            let site = Site {
                owner: "test",
                operation: "read",
                point: "buffer",
            };
            plan.fail_at(site, 1).map_err(|_| "plan")?;
            let scope = plan.install(&mut probe).map_err(|_| "install")?;
            let mut owner = LaneAccount::new(context);
            {
                let lane = owner.root().ok_or("root")?;
                let mut calls = 0;
                let stopped = with_allocation_site(&probe, &lane, "test", "read", |selected| {
                    request_allocation(selected, "read", "buffer", Count::from_u64(3), || {
                        calls += 1;
                        Ok::<_, HostResourceFailure>(7)
                    })
                })
                .map_err(|_| "scope")?;
                assert!(stopped.is_err());
                assert_eq!(calls, 0);
                let snapshot = probe.snapshot().map_err(|_| "snapshot")?;
                assert_eq!(snapshot.usage.spent_or_peak.work, Count::from_u64(544));
                assert_eq!(snapshot.usage.allocation_requests, Count::from_u64(1));
                assert!(snapshot.failure.is_some());
                let events = probe.events().map_err(|_| "events")?;
                assert_eq!(
                    events.iter().map(|event| event.kind).collect::<Vec<_>>(),
                    vec![
                        EventKind::AdmissionRequested,
                        EventKind::Admitted,
                        EventKind::ActionStarted,
                        EventKind::ActionFailed,
                    ]
                );
            }
            drop(scope);
            let _report = owner.finish();
            Ok(())
        }

        /// ´test:unit:recorder-incomplete-trace-refuses-evidence´
        #[test]
        fn recorder_incomplete_trace_refuses_evidence() -> Result<(), &'static str> {
            let mut context = begin(Some(Allowance::Unbounded));
            let probe = AccountProbe::attach(&mut context, 1).map_err(|_| "attach")?;
            let mut owner = LaneAccount::new(context);
            {
                let lane = owner.root().ok_or("root")?;
                let value = with_allocation_site(&probe, &lane, "test", "read", |selected| {
                    request_allocation(selected, "read", "buffer", Count::from_u64(3), || {
                        Ok::<_, HostResourceFailure>(7)
                    })
                })
                .map_err(|_| "scope")?
                .map_err(|_| "allocation")?;
                assert_eq!(value, 7);
                assert_eq!(
                    probe.events().err().ok_or("trace refusal")?.kind,
                    SetupFailureKind::TraceUnavailable
                );
                assert_eq!(
                    probe.snapshot().err().ok_or("snapshot refusal")?.kind,
                    SetupFailureKind::TraceUnavailable
                );
            }
            let _report = owner.finish();
            Ok(())
        }

        /// ´test:unit:recorder-points-have-independent-ordinals´
        #[test]
        fn recorder_points_have_independent_ordinals() -> Result<(), &'static str> {
            let mut context = begin(Some(Allowance::Unbounded));
            let probe = AccountProbe::attach(&mut context, 16).map_err(|_| "attach")?;
            let mut owner = LaneAccount::new(context);
            {
                let lane = owner.root().ok_or("root")?;
                with_allocation_site(&probe, &lane, "test", "multi", |selected| {
                    for point in ["first", "second", "first"] {
                        let value = request_allocation(selected, "multi", point, Count::from_u64(1), || {
                            Ok::<_, HostResourceFailure>(7)
                        });
                        assert!(value.is_ok());
                    }
                })
                .map_err(|_| "scope")?;
                let events = probe.events().map_err(|_| "events")?;
                let requests: Vec<_> = events
                    .iter()
                    .filter(|event| event.kind == EventKind::AdmissionRequested)
                    .copied()
                    .collect();
                assert_eq!(requests.len(), 3);
                assert_eq!(requests.first().ok_or("first")?.site.point, "first");
                assert_eq!(requests.first().ok_or("first")?.ordinal, 1);
                assert_eq!(requests.get(1).ok_or("second")?.site.point, "second");
                assert_eq!(requests.get(1).ok_or("second")?.ordinal, 1);
                assert_eq!(requests.get(2).ok_or("third")?.site.point, "first");
                assert_eq!(requests.get(2).ok_or("third")?.ordinal, 2);
            }
            let _report = owner.finish();
            Ok(())
        }

        /// ´test:unit:recorder-refusal-precedes-host-request´
        #[test]
        fn recorder_refusal_precedes_host_request() -> Result<(), &'static str> {
            let mut ceiling = crate::account::defaults_v0();
            ceiling.work = Count::zero();
            let mut context = begin(Some(Allowance::Bounded(ceiling)));
            let mut probe = AccountProbe::attach(&mut context, 8).map_err(|_| "attach")?;
            let mut plan = AllocationPlan::new();
            plan.fail_at(
                Site {
                    owner: "test",
                    operation: "refuse",
                    point: "buffer",
                },
                1,
            )
            .map_err(|_| "plan")?;
            let _scope = plan.install(&mut probe).map_err(|_| "install")?;
            let mut owner = LaneAccount::new(context);
            {
                let lane = owner.root().ok_or("root")?;
                let mut calls = 0;
                let stopped = with_allocation_site(&probe, &lane, "test", "refuse", |selected| {
                    request_allocation(selected, "refuse", "buffer", Count::from_u64(3), || {
                        calls += 1;
                        Ok::<_, HostResourceFailure>(7)
                    })
                })
                .map_err(|_| "scope")?;
                assert!(stopped.is_err());
                assert_eq!(calls, 0);
                let events = probe.events().map_err(|_| "events")?;
                assert_eq!(
                    events.iter().map(|event| event.kind).collect::<Vec<_>>(),
                    vec![EventKind::AdmissionRequested, EventKind::RefusalLatched]
                );
                assert_eq!(
                    probe.snapshot().map_err(|_| "snapshot")?.usage.allocation_requests,
                    Count::zero()
                );
            }
            let _report = owner.finish();
            Ok(())
        }

        /// ´test:unit:recorder-selects-only-the-declared-point´
        #[test]
        fn recorder_selects_only_the_declared_point() -> Result<(), &'static str> {
            let mut context = begin(Some(Allowance::Unbounded));
            let mut probe = AccountProbe::attach(&mut context, 16).map_err(|_| "attach")?;
            let mut plan = AllocationPlan::new();
            plan.fail_at(
                Site {
                    owner: "test",
                    operation: "multi",
                    point: "second",
                },
                1,
            )
            .map_err(|_| "plan")?;
            let _scope = plan.install(&mut probe).map_err(|_| "install")?;
            let mut owner = LaneAccount::new(context);
            {
                let lane = owner.root().ok_or("root")?;
                with_allocation_site(&probe, &lane, "test", "multi", |selected| -> Result<(), &'static str> {
                    request_allocation(selected, "multi", "first", Count::from_u64(1), || {
                        Ok::<_, HostResourceFailure>(7)
                    })
                    .map_err(|_| "first")?;
                    let mut second_calls = 0;
                    let second = request_allocation(selected, "multi", "second", Count::from_u64(1), || {
                        second_calls += 1;
                        Ok::<_, HostResourceFailure>(9)
                    });
                    assert!(second.is_err());
                    assert_eq!(second_calls, 0);
                    Ok(())
                })
                .map_err(|_| "scope")??;
                let events = probe.events().map_err(|_| "events")?;
                assert_eq!(events.len(), 8);
                assert_eq!(events.first().ok_or("first event")?.site.point, "first");
                assert_eq!(events.get(4).ok_or("second event")?.site.point, "second");
                assert_eq!(events.get(3).ok_or("first finish")?.kind, EventKind::ActionCompleted);
                assert_eq!(events.last().ok_or("second finish")?.kind, EventKind::ActionFailed);
                assert_eq!(
                    probe.snapshot().map_err(|_| "snapshot")?.usage.spent_or_peak.work,
                    Count::from_u64(1_088)
                );
            }
            let _report = owner.finish();
            Ok(())
        }

        /// ´test:unit:recorder-unannotated-request-keeps-product-result´
        #[test]
        fn recorder_unannotated_request_keeps_product_result() -> Result<(), &'static str> {
            let mut context = begin(Some(Allowance::Unbounded));
            let probe = AccountProbe::attach(&mut context, 8).map_err(|_| "attach")?;
            let mut owner = LaneAccount::new(context);
            {
                let lane = owner.root().ok_or("root")?;
                let value = request_allocation(&lane, "read", "buffer", Count::from_u64(1), || {
                    Ok::<_, HostResourceFailure>(7)
                })
                .map_err(|_| "request")?;
                assert_eq!(value, 7);
                assert_eq!(
                    probe.events().err().ok_or("evidence refusal")?.kind,
                    SetupFailureKind::TraceUnavailable
                );
            }
            let _report = owner.finish();
            Ok(())
        }

        /// ´test:unit:recorder-nested-scopes-restore-their-sites´
        #[test]
        fn recorder_nested_scopes_restore_their_sites() -> Result<(), &'static str> {
            let mut context = begin(Some(Allowance::Unbounded));
            let probe = AccountProbe::attach(&mut context, 16).map_err(|_| "attach")?;
            let mut owner = LaneAccount::new(context);
            {
                let lane = owner.root().ok_or("root")?;
                with_allocation_site(&probe, &lane, "outer", "read", |selected| -> Result<(), &'static str> {
                    with_allocation_site(&probe, selected, "inner", "read", |inner| {
                        request_allocation(inner, "read", "buffer", Count::from_u64(1), || {
                            Ok::<_, HostResourceFailure>(7)
                        })
                    })
                    .map_err(|_| "inner scope")?
                    .map_err(|_| "inner allocation")?;
                    request_allocation(selected, "read", "buffer", Count::from_u64(1), || {
                        Ok::<_, HostResourceFailure>(9)
                    })
                    .map_err(|_| "outer allocation")?;
                    Ok(())
                })
                .map_err(|_| "outer scope")??;
                let events = probe.events().map_err(|_| "events")?;
                assert_eq!(events.first().ok_or("first")?.site.owner, "inner");
                assert_eq!(events.get(4).ok_or("fifth")?.site.owner, "outer");
            }
            let _report = owner.finish();
            Ok(())
        }

        /// ´test:unit:recorder-plan-is-probe-local-and-scoped´
        #[test]
        fn recorder_plan_is_probe_local_and_scoped() -> Result<(), &'static str> {
            let mut first_context = begin(Some(Allowance::Unbounded));
            let mut first = AccountProbe::attach(&mut first_context, 16).map_err(|_| "first attach")?;
            let mut second_context = begin(Some(Allowance::Unbounded));
            let second = AccountProbe::attach(&mut second_context, 16).map_err(|_| "second attach")?;
            let mut plan = AllocationPlan::new();
            plan.fail_at(
                Site {
                    owner: "first",
                    operation: "read",
                    point: "buffer",
                },
                1,
            )
            .map_err(|_| "plan")?;
            let scope = plan.install(&mut first).map_err(|_| "install")?;
            assert_eq!(
                plan.install(&mut first).err().ok_or("overlap")?.kind,
                SetupFailureKind::HookBusy
            );
            let mut first_owner = LaneAccount::new(first_context);
            let mut second_owner = LaneAccount::new(second_context);
            {
                let first_lane = first_owner.root().ok_or("first root")?;
                let second_lane = second_owner.root().ok_or("second root")?;
                assert_eq!(
                    with_allocation_site(&first, &second_lane, "foreign", "read", |_| ())
                        .err()
                        .ok_or("foreign")?
                        .kind,
                    SetupFailureKind::UnsupportedState
                );
                let second_value = with_allocation_site(&second, &second_lane, "second", "read", |selected| {
                    request_allocation(selected, "read", "buffer", Count::from_u64(1), || {
                        Ok::<_, HostResourceFailure>(7)
                    })
                })
                .map_err(|_| "second scope")?
                .map_err(|_| "second request")?;
                assert_eq!(second_value, 7);
                let first_result = with_allocation_site(&first, &first_lane, "first", "read", |selected| {
                    request_allocation(selected, "read", "buffer", Count::from_u64(1), || {
                        Ok::<_, HostResourceFailure>(9)
                    })
                })
                .map_err(|_| "first scope")?;
                assert!(first_result.is_err());
                assert!(second.snapshot().map_err(|_| "second snapshot")?.failure.is_none());
            }
            drop(scope);
            let _first_report = first_owner.finish();
            let _second_report = second_owner.finish();
            Ok(())
        }

        /// ´test:unit:recorder-host-failure-preserves-the-first-cause´
        #[test]
        fn recorder_host_failure_preserves_the_first_cause() -> Result<(), &'static str> {
            let mut context = begin(Some(Allowance::Unbounded));
            let probe = AccountProbe::attach(&mut context, 16).map_err(|_| "attach")?;
            let mut owner = LaneAccount::new(context);
            {
                let lane = owner.root().ok_or("root")?;
                let mut calls = 0;
                let result = with_allocation_site(&probe, &lane, "test", "fail", |selected| {
                    request_allocation(selected, "fail", "buffer", Count::from_u64(2), || {
                        calls += 1;
                        Err::<u8, _>(HostResourceFailure {
                            phase: "host",
                            requested: None,
                        })
                    })
                })
                .map_err(|_| "scope")?;
                assert!(result.is_err());
                assert_eq!(calls, 1);
                let snapshot = probe.snapshot().map_err(|_| "snapshot")?;
                assert!(matches!(
                    snapshot.failure,
                    Some(crate::account::OperationFailure::HostResourceFailure(_))
                ));
                assert_eq!(snapshot.usage.spent_or_peak.work, Count::from_u64(544));
                assert_eq!(
                    probe.events().map_err(|_| "events")?.last().ok_or("last")?.kind,
                    EventKind::ActionFailed
                );
            }
            let _report = owner.finish();
            Ok(())
        }

        /// ´test:unit:recorder-unwind-restores-outer-annotation´
        #[test]
        fn recorder_unwind_restores_outer_annotation() -> Result<(), &'static str> {
            use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

            let mut context = begin(Some(Allowance::Unbounded));
            let probe = AccountProbe::attach(&mut context, 16).map_err(|_| "attach")?;
            let mut owner = LaneAccount::new(context);
            {
                let lane = owner.root().ok_or("root")?;
                with_allocation_site(&probe, &lane, "outer", "read", |selected| -> Result<(), &'static str> {
                    let unwound = catch_unwind(AssertUnwindSafe(|| {
                        let _: Result<(), _> = with_allocation_site(&probe, selected, "inner", "read", |_| {
                            resume_unwind(Box::new(1u8));
                        });
                    }));
                    assert!(unwound.is_err());
                    request_allocation(selected, "read", "buffer", Count::from_u64(1), || {
                        Ok::<_, HostResourceFailure>(7)
                    })
                    .map_err(|_| "request")?;
                    Ok(())
                })
                .map_err(|_| "scope")??;
                assert_eq!(
                    probe.events().map_err(|_| "events")?.first().ok_or("first")?.site.owner,
                    "outer"
                );
            }
            let _report = owner.finish();
            Ok(())
        }
    }
}

#[cfg(feature = "test-support")]
pub use account_recorder::*;

/// Requested bytes, charged call count, and charged cumulative bytes.
pub type Requests = Vec<(usize, usize, usize)>;
thread_local! {
    static REQUESTS: RefCell<Requests> = const { RefCell::new(Vec::new()) };
    static FAIL_NEXT: Cell<bool> = const { Cell::new(false) };
    static ARMED: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn requested(amount: usize, usage: &crate::EncodingUsage) -> Result<(), ()> {
    if ARMED.with(Cell::get) {
        REQUESTS.with_borrow_mut(|calls| calls.push((amount, usage.allocation_calls, usage.allocation_bytes)));
    }
    if FAIL_NEXT.with(|flag| flag.replace(false)) {
        return Err(());
    }
    Ok(())
}

/// Clear the current thread's reservation record and failure request.
pub fn clear() {
    REQUESTS.with_borrow_mut(Vec::clear);
    FAIL_NEXT.with(|flag| flag.set(false));
    ARMED.with(|armed| armed.set(true));
}

/// Refuse the next executed reservation on this thread.
pub fn fail_next() {
    FAIL_NEXT.with(|flag| flag.set(true));
}

/// Recorded reservation requests on the current thread.
pub fn calls() -> Requests {
    ARMED.with(|armed| armed.set(false));
    REQUESTS.with_borrow(Clone::clone)
}

/// Assert that all executed reservations were charged before the site ran.
///
/// # Panics
/// Panics when the captured requests and usage disagree, which a correct reservation path cannot arrange.
pub fn accounted(usage: &crate::EncodingUsage) {
    let mut total = 0;
    for (index, (amount, count, bytes)) in calls().into_iter().enumerate() {
        total += amount;
        assert_eq!(count, index + 1, "charge precedes reservation-site execution");
        assert_eq!(bytes, total, "bytes charged before site execution");
    }
    assert_eq!(usage.allocation_bytes, total, "usage retains exact requests on every outcome");
    assert_eq!(usage.allocation_calls, calls().len());
}

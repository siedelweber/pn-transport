//! A question's retained part and evidence (´[DESIGN-sig:operation:attempt-part]´).

use core::cell::Cell;
use core::fmt;
use core::ops::Deref;

use crate::{CommonFinding, CoverageUnit, Ending, Established, Outcome, Raise, Settlement, StopCause, Usage};

/// What a facility supplies for every question of its kind
/// (´[DESIGN-sig:operation:attempt-part]´).
pub trait AttemptPart {
    /// The error lent for a refused product or an invalid description, even for checks alone
    /// (´[DESIGN-sig:operation:attempt-part]´).
    type Error: core::error::Error;

    /// The owner of a further question. It never reopens the refused question
    /// (´[DESIGN-dec:operation:continuation-offer]´).
    type Continuation;

    /// The facility alone must be able to make a key so a caller cannot exchange two parts
    /// (´[DESIGN-sig:operation:attempt-part]´).
    type Key;

    /// The type of the owner retained by one outstanding entry
    /// (´[DESIGN-def:operation:settlement]´).
    type Owner;
}

/// A part that supplies a requested value
/// (´[DESIGN-sig:operation:attempt-part]´).
pub trait HasValue: AttemptPart {
    /// The requested value
    /// (´[DESIGN-sig:operation:attempt-part]´).
    type Value;

    /// The facility supplies the established value to `Attempt::into_value`
    /// (´[DESIGN-sig:operation:attempt-part]´).
    fn extract_value(self) -> Self::Value;
}

/// A part with content that can be taken once
/// (´[DESIGN-sig:operation:attempt-part]´).
pub trait HasContent: AttemptPart {
    /// The content retained beside the result
    /// (´[DESIGN-sig:operation:attempt-part]´).
    type Content;

    /// The facility supplies retained content for `Attempt::take_content`
    /// (´[DESIGN-sig:operation:attempt-part]´).
    fn extract_content(&mut self) -> Option<Self::Content>;
}

/// A part that lends the acceptance decision fixed at return
/// (´[DESIGN-dec:operation:acceptance-decision]´).
pub trait HasAcceptance: AttemptPart {
    /// The view when the selected requirements hold
    /// (´[DESIGN-dec:operation:acceptance-decision]´).
    type View<'a>
    where
        Self: 'a;

    /// The reasons the requirements were unmet
    /// (´[DESIGN-dec:operation:acceptance-decision]´).
    type Unmet<'a>
    where
        Self: 'a;

    /// The facility lends its stored decision to `Attempt::require`
    /// (´[DESIGN-dec:operation:acceptance-decision]´).
    ///
    /// # Errors
    /// Returns the unmet requirements if acceptance failed.
    fn assess(&self) -> Result<Self::View<'_>, Self::Unmet<'_>>;
}

/// A part with execution state to release
/// (´[DESIGN-sig:operation:attempt-part]´).
pub trait HasExecution: AttemptPart {
    /// The facility releases execution state for `Attempt::dispose`
    /// (´[DESIGN-sig:operation:attempt-part]´).
    fn release_execution(&mut self);
}

/// A question's retained evidence and the part supplied by its facility
/// (´[DESIGN-sig:operation:attempt-part]´).
///
/// The caller can borrow the part for reading
/// (´[DESIGN-sig:operation:attempt-part]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read<P: AttemptPart>(a: &Attempt<P>) -> &P { a }
/// ```
///
/// ```compile_fail,E0596
/// use pn_operation_account::*;
/// fn read<P: AttemptPart>(a: &mut Attempt<P>) -> &mut P { a }
/// ```
///
/// The facility supplies the key for a change
/// (´[DESIGN-sig:operation:attempt-part]´).
///
/// ```
/// use pn_operation_account::*;
/// fn change<P: AttemptPart>(a: &mut Attempt<P>, key: P::Key) { a.part_mut(key); }
/// ```
///
/// ```compile_fail,E0061
/// use pn_operation_account::*;
/// fn change<P: AttemptPart>(a: &mut Attempt<P>, key: P::Key) { a.part_mut(); }
/// ```
///
/// An unrelated value cannot stand in for the facility key
/// (´[DESIGN-sig:operation:attempt-part]´).
///
/// ```
/// use pn_operation_account::*;
/// fn change<P: AttemptPart>(a: &mut Attempt<P>, key: P::Key) { a.part_mut(key); }
/// ```
///
/// ```compile_fail,E0308
/// use pn_operation_account::*;
/// fn change<P: AttemptPart>(a: &mut Attempt<P>, _key: P::Key) { a.part_mut(()); }
/// ```
///
/// A caller cannot construct the attempt of a facility
/// (´[DESIGN-sig:operation:attempt-part]´).
///
/// ```
/// use pn_operation_account::*;
/// fn keep<P: AttemptPart>(a: Attempt<P>) -> Attempt<P> { a }
/// ```
///
/// ```compile_fail,E0451
/// use pn_operation_account::*;
/// fn keep<P: AttemptPart>(a: Attempt<P>) -> Attempt<P> { Attempt { ..a } }
/// ```
///
/// An attempt cannot be shared across threads, even when its part can
/// (´[DESIGN-dec:compatibility:public-thread-promises]´).
///
/// ```
/// use pn_operation_account::*;
/// struct Local;
/// struct Key(());
/// impl AttemptPart for Local {
///     type Error = core::fmt::Error;
///     type Continuation = ();
///     type Key = Key;
///     type Owner = ();
/// }
/// fn need<T: Sync>() {}
/// need::<Local>();
/// fn movable<T: Send>() {}
/// movable::<Attempt<Local>>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// struct Local;
/// struct Key(());
/// impl AttemptPart for Local {
///     type Error = core::fmt::Error;
///     type Continuation = ();
///     type Key = Key;
///     type Owner = ();
/// }
/// fn need<T: Sync>() {}
/// need::<Local>();
/// need::<Attempt<Local>>();
/// fn movable<T: Send>() {}
/// movable::<Attempt<Local>>();
/// ```
///
/// Driving a close needs an exclusive loan
/// (´[DESIGN-sig:operation:settle]´).
///
/// ```
/// use pn_operation_account::*;
/// async fn drive<P: AttemptPart>(a: &mut Attempt<P>) { a.settle().await; }
/// ```
///
/// ```compile_fail,E0596
/// use pn_operation_account::*;
/// async fn drive<P: AttemptPart>(a: &Attempt<P>) { a.settle().await; }
/// ```
///
/// Moving an attempt requires a movable part, its error, its continuation and each duty owner.
/// Even a shareable part leaves the attempt itself unavailable for sharing
/// (´[DESIGN-dec:operation:extraction]´),
/// (´[DESIGN-dec:compatibility:public-thread-promises]´).
///
/// ```
/// use pn_operation_account::*;
/// fn movable<P: AttemptPart + Send>()
/// where
///     P::Owner: Send,
///     P::Error: Send,
///     P::Continuation: Send,
/// {
///     fn need<T: Send>() {}
///     need::<Attempt<P>>();
///     need::<AttemptError<Attempt<P>>>();
/// }
/// ```
/// A movable part and movable retained types allow a move
/// (´[DESIGN-dec:operation:extraction]´).
///
/// ```
/// use pn_operation_account::*;
/// struct Local;
/// struct Key(());
/// impl AttemptPart for Local {
///     type Error = core::fmt::Error;
///     type Continuation = ();
///     type Key = Key;
///     type Owner = ();
/// }
/// fn movable<T: Send>() {}
/// movable::<Attempt<Local>>();
/// ```
///
/// A thread-bound `Owner` keeps the attempt on its thread
/// (´[DESIGN-dec:operation:extraction]´).
///
/// ```
/// use pn_operation_account::*;
/// struct Local;
/// struct Key(());
/// impl AttemptPart for Local {
///     type Error = core::fmt::Error;
///     type Continuation = ();
///     type Key = Key;
///     type Owner = ();
/// }
/// fn need<T: Send>() {}
/// need::<Attempt<Local>>();
/// ```
///
/// A thread-bound facility part keeps the attempt on its thread
/// (´[DESIGN-dec:operation:extraction]´).
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// struct Local;
/// struct Key(());
/// impl AttemptPart for Local {
///     type Error = core::fmt::Error;
///     type Continuation = ();
///     type Key = Key;
///     type Owner = std::rc::Rc<()>;
/// }
/// fn need<T: Send>() {}
/// need::<Attempt<Local>>();
/// ```
///
/// A thread-bound `Continuation` keeps the attempt on its thread
/// (´[DESIGN-dec:operation:extraction]´).
///
/// ```
/// use pn_operation_account::*;
/// struct Local;
/// struct Key(());
/// impl AttemptPart for Local {
///     type Error = core::fmt::Error;
///     type Continuation = ();
///     type Key = Key;
///     type Owner = ();
/// }
/// fn need<T: Send>() {}
/// need::<Attempt<Local>>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// struct Local;
/// struct Key(());
/// impl AttemptPart for Local {
///     type Error = core::fmt::Error;
///     type Continuation = std::rc::Rc<()>;
///     type Key = Key;
///     type Owner = ();
/// }
/// fn need<T: Send>() {}
/// need::<Attempt<Local>>();
/// ```
///
/// A thread-bound `Error` keeps the attempt on its thread
/// (´[DESIGN-dec:operation:extraction]´).
///
/// ```
/// use pn_operation_account::*;
/// struct Local;
/// struct Key(());
/// impl AttemptPart for Local {
///     type Error = core::fmt::Error;
///     type Continuation = ();
///     type Key = Key;
///     type Owner = ();
/// }
/// fn need<T: Send>() {}
/// need::<Attempt<Local>>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// struct Local;
/// #[derive(Debug)]
/// struct Failure(std::rc::Rc<()>);
/// impl core::fmt::Display for Failure {
///     fn fmt(&self, out: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { out.write_str("failure") }
/// }
/// impl core::error::Error for Failure {}
/// struct Key(());
/// impl AttemptPart for Local {
///     type Error = Failure;
///     type Continuation = ();
///     type Key = Key;
///     type Owner = ();
/// }
/// fn need<T: Send>() {}
/// need::<Attempt<Local>>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// struct Local(std::rc::Rc<()>);
/// struct Key(());
/// impl AttemptPart for Local {
///     type Error = core::fmt::Error;
///     type Continuation = ();
///     type Key = Key;
///     type Owner = ();
/// }
/// fn movable<T: Send>() {}
/// movable::<Attempt<Local>>();
/// ```
/// The caller cannot require `Clone` of this evidence
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// struct Part;
/// struct Key(());
/// impl AttemptPart for Part {
///     type Error = core::fmt::Error;
///     type Continuation = ();
///     type Key = Key;
///     type Owner = ();
/// }
/// fn need<T: Clone>() {}
/// need::<Usage>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// struct Part;
/// struct Key(());
/// impl AttemptPart for Part {
///     type Error = core::fmt::Error;
///     type Continuation = ();
///     type Key = Key;
///     type Owner = ();
/// }
/// fn need<T: Clone>() {}
/// need::<Attempt<Part>>();
/// ```
///
/// The caller cannot require `PartialEq` of this evidence
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// struct Part;
/// struct Key(());
/// impl AttemptPart for Part {
///     type Error = core::fmt::Error;
///     type Continuation = ();
///     type Key = Key;
///     type Owner = ();
/// }
/// fn need<T: PartialEq>() {}
/// need::<Ending>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// struct Part;
/// struct Key(());
/// impl AttemptPart for Part {
///     type Error = core::fmt::Error;
///     type Continuation = ();
///     type Key = Key;
///     type Owner = ();
/// }
/// fn need<T: PartialEq>() {}
/// need::<Attempt<Part>>();
/// ```
///
/// A caller cannot take the private part out of an attempt
/// (´[DESIGN-sig:operation:attempt-part]´).
///
/// ```
/// use pn_operation_account::*;
/// fn keep<P: AttemptPart>(a: Attempt<P>) -> Attempt<P> { a }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn keep<P: AttemptPart>(a: Attempt<P>) -> P { a.part }
/// ```
///
/// A reader can inspect any facility's retained attempt
/// (´[DESIGN-sig:operation:attempt-part]´).
///
/// ```
/// use pn_operation_account::*;
/// fn readings<P: AttemptPart>(a: &Attempt<P>) {
///     let _: &Ending = a.ending();
///     let _: Option<&Outcome> = a.outcome();
///     let _: &Usage = a.usage();
///     let _: &Usage = a.settlement_usage();
///     let _: &[CoverageUnit] = a.coverage();
///     let _: &[CommonFinding] = a.common_findings();
///     let _: &[StopCause] = a.secondary_causes();
///     let _: &Settlement<P::Owner> = a.settlement();
///     let _: Option<&P::Error> = a.refusal_error();
/// }
/// fn offer<P: AttemptPart>(a: &mut Attempt<P>, raise: Raise) {
///     let _: Option<P::Continuation> = a.take_offer(raise);
///     a.relinquish_offer();
/// }
/// ```
pub struct Attempt<P: AttemptPart> {
    part: P,
    ending: Ending,
    usage: Usage,
    settlement: Settlement<P::Owner>,
    secondary: Vec<StopCause>,
    findings: Vec<CommonFinding>,
    marker: core::marker::PhantomData<(Cell<()>, P::Error, P::Continuation)>,
}

impl<P: AttemptPart> Deref for Attempt<P> {
    type Target = P;

    fn deref(&self) -> &P {
        &self.part
    }
}

impl<P: AttemptPart> fmt::Debug for Attempt<P> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::unwritten((self, formatter))
    }
}

impl<P: AttemptPart> Attempt<P> {
    /// Borrow the facility part for writing with its key
    /// (´[DESIGN-sig:operation:attempt-part]´).
    pub fn part_mut(&mut self, _key: P::Key) -> &mut P {
        &mut self.part
    }

    /// How this question ended
    /// (´[DESIGN-sig:operation:attempt-part]´).
    #[must_use]
    // Justified: The signature promises a reading without constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "Only a stored reading is promised")]
    pub fn ending(&self) -> &Ending {
        &self.ending
    }

    /// The outcome where one was reached
    /// (´[DESIGN-def:operation:attempt]´).
    #[must_use]
    // Justified: The signature promises a reading without constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "Only a stored reading is promised")]
    pub fn outcome(&self) -> Option<&Outcome> {
        match &self.ending {
            Ending::Outcome(outcome) => Some(outcome),
            Ending::UnfinishedCancellationObserved => None,
        }
    }

    /// The fixed account at first curtailment or completion
    /// (´[DESIGN-dec:operation:observation-snapshots]´).
    #[must_use]
    // Justified: The signature promises a reading without constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "Only a stored reading is promised")]
    pub fn usage(&self) -> &Usage {
        &self.usage
    }

    /// The whole account as far as settlement has progressed at this call
    /// (´[DESIGN-dec:operation:observation-snapshots]´).
    #[must_use]
    pub fn settlement_usage(&self) -> &Usage {
        crate::unwritten(self)
    }

    /// The coverage units of the same reading as `usage()`, including work left unjudged
    /// (´[DESIGN-dec:operation:observation-snapshots]´).
    #[must_use]
    pub fn coverage(&self) -> &[CoverageUnit] {
        self.usage.coverage()
    }

    /// The common parts of the findings in finding order
    /// (´[DESIGN-sig:operation:attempt-part]´).
    #[must_use]
    pub fn common_findings(&self) -> &[CommonFinding] {
        &self.findings
    }

    /// Other causes reached beside the ending, with no promised order
    /// (´[DESIGN-dec:operation:extraction]´).
    #[must_use]
    pub fn secondary_causes(&self) -> &[StopCause] {
        &self.secondary
    }

    /// The current state of the duties
    /// (´[DESIGN-def:operation:settlement]´).
    #[must_use]
    // Justified: The signature promises a reading without constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "Only a stored reading is promised")]
    pub fn settlement(&self) -> &Settlement<P::Owner> {
        &self.settlement
    }

    /// Drive authorized closes and return the current settlement
    /// (´[DESIGN-sig:operation:settle]´).
    // Justified: Driving the close awaits its implementation.
    #[expect(clippy::unused_async, reason = "The closing continuation will be awaited")]
    pub async fn settle(&mut self) -> &Settlement<P::Owner> {
        crate::unwritten(self)
    }

    /// Take the remaining offer with an increase of permission
    /// (´[DESIGN-dec:operation:continuation-offer]´).
    pub fn take_offer(&mut self, raise: Raise) -> Option<P::Continuation> {
        crate::unwritten((self, raise))
    }

    /// Release an unused offer
    /// (´[DESIGN-dec:operation:continuation-offer]´).
    pub fn relinquish_offer(&mut self) {
        crate::unwritten(self)
    }

    /// The error for a refused product or an invalid description, even for checks alone
    /// (´[DESIGN-sig:operation:attempt-part]´).
    #[must_use]
    pub fn refusal_error(&self) -> Option<&P::Error> {
        crate::unwritten(self)
    }
}

/// Take the established value or retain the entire failed attempt
/// (´[DESIGN-sig:operation:attempt-part]´).
///
/// ```
/// use pn_operation_account::*;
/// fn use_part<P: HasValue>(a: Attempt<P>) { let _ = a.into_value(); }
/// ```
///
/// ```compile_fail,E0599
/// use pn_operation_account::*;
/// fn use_part<P: AttemptPart>(a: Attempt<P>) { let _ = a.into_value(); }
/// ```
impl<P: HasValue> Attempt<P> {
    /// Take the established value or retain the entire failed attempt
    /// (´[DESIGN-sig:operation:attempt-part]´).
    ///
    /// # Errors
    /// Returns the attempt when the requested value was not established.
    pub fn into_value(self) -> Result<Established<P::Value>, AttemptError<Self>> {
        crate::unwritten(self)
    }
}

/// Take retained content. This releases an open offer if continuing needs that content
/// (´[DESIGN-dec:operation:extraction]´).
///
/// ```
/// use pn_operation_account::*;
/// fn use_part<P: HasContent>(a: &mut Attempt<P>) { let _ = a.take_content(); }
/// ```
///
/// ```compile_fail,E0599
/// use pn_operation_account::*;
/// fn use_part<P: AttemptPart>(a: &mut Attempt<P>) { let _ = a.take_content(); }
/// ```
impl<P: HasContent> Attempt<P> {
    /// Take retained content. This releases an open offer if continuing needs that content
    /// (´[DESIGN-dec:operation:extraction]´).
    #[must_use]
    pub fn take_content(&mut self) -> Option<P::Content> {
        crate::unwritten(self)
    }
}

/// Borrow the fixed acceptance decision for the selected requirements
/// (´[DESIGN-dec:operation:acceptance-decision]´).
///
/// ```
/// use pn_operation_account::*;
/// fn use_part<P: HasAcceptance>(a: &Attempt<P>) { let _ = a.require(); }
/// ```
///
/// ```compile_fail,E0599
/// use pn_operation_account::*;
/// fn use_part<P: AttemptPart>(a: &Attempt<P>) { let _ = a.require(); }
/// ```
impl<P: HasAcceptance> Attempt<P> {
    /// Borrow the fixed acceptance decision for the selected requirements
    /// (´[DESIGN-dec:operation:acceptance-decision]´).
    ///
    /// # Errors
    /// Returns the unmet requirements when acceptance fails.
    pub fn require(&self) -> Result<P::View<'_>, P::Unmet<'_>> {
        self.part.assess()
    }
}

/// Relinquish any open offer before releasing the retained execution state
/// (´[DESIGN-def:operation:attempt]´).
///
/// ```
/// use pn_operation_account::*;
/// fn use_part<P: HasExecution>(a: &mut Attempt<P>) { let _ = a.dispose(); }
/// ```
///
/// ```compile_fail,E0599
/// use pn_operation_account::*;
/// fn use_part<P: AttemptPart>(a: &mut Attempt<P>) { let _ = a.dispose(); }
/// ```
impl<P: HasExecution> Attempt<P> {
    /// Relinquish any open offer before releasing the retained execution state
    /// (´[DESIGN-def:operation:attempt]´).
    pub fn dispose(&mut self) {
        crate::unwritten(self)
    }
}

/// The error that owns an attempt which yielded no value
/// (´[DESIGN-dec:operation:extraction]´).
///
/// A borrowed part limits the lifetime of an erased error
/// (´[DESIGN-dec:operation:extraction]´).
///
/// ```
/// use pn_operation_account::*;
/// struct Local<'a>(&'a u8);
/// struct Key(());
/// impl AttemptPart for Local<'_> {
///     type Error = core::fmt::Error;
///     type Continuation = ();
///     type Key = Key;
///     type Owner = ();
/// }
/// fn pass<'a>(r: Result<(), AttemptError<Attempt<Local<'a>>>>) -> Result<(), Box<dyn core::error::Error + 'a>> {
///     r?;
///     Ok(())
/// }
/// ```
///
/// ```compile_fail
/// use pn_operation_account::*;
/// struct Local<'a>(&'a u8);
/// struct Key(());
/// impl AttemptPart for Local<'_> {
///     type Error = core::fmt::Error;
///     type Continuation = ();
///     type Key = Key;
///     type Owner = ();
/// }
/// fn pass<'a>(r: Result<(), AttemptError<Attempt<Local<'a>>>>) -> Result<(), Box<dyn core::error::Error>> {
///     r?;
///     Ok(())
/// }
/// ```
///
/// The enclosing text and error need no text on the part
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// struct Local;
/// struct Key(());
/// impl AttemptPart for Local {
///     type Error = core::fmt::Error;
///     type Continuation = ();
///     type Key = Key;
///     type Owner = ();
/// }
/// fn error<T: core::error::Error + core::fmt::Display>() {}
/// fn debug<T: core::fmt::Debug>() {}
/// error::<AttemptError<Attempt<Local>>>();
/// debug::<Attempt<Local>>();
/// debug::<Established<Local>>();
/// debug::<Settlement<Local>>();
/// ```
///
/// An error that can move with its part can still hold a loan
/// (´[DESIGN-dec:operation:extraction]´).
///
/// ```
/// use pn_operation_account::*;
/// fn pass<'a, P: AttemptPart + Send + 'a>(e: AttemptError<Attempt<P>>) -> Box<dyn core::error::Error + Send + 'a>
/// where P::Owner: Send + 'a, P::Error: Send + 'a, P::Continuation: Send + 'a { Box::new(e) }
/// ```
///
/// ```compile_fail,E0310
/// use pn_operation_account::*;
/// fn pass<P: AttemptPart + Send>(e: AttemptError<Attempt<P>>) -> Box<dyn core::error::Error + Send>
/// where P::Owner: Send, P::Error: Send, P::Continuation: Send { Box::new(e) }
/// ```
///
/// The caller cannot require equality of two retained errors
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// fn eq<T: PartialEq>() {}
/// eq::<Ending>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn eq<T: PartialEq>() {}
/// eq::<AttemptError<()>>();
/// ```
///
/// Only a mutable loan of the error can lend its attempt for writing
/// (´[DESIGN-sig:operation:attempt-part]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read<A>(e: &AttemptError<A>) -> &A { e.attempt() }
/// ```
///
/// ```compile_fail,E0596
/// use pn_operation_account::*;
/// fn read<A>(e: &AttemptError<A>) -> &mut A { e.attempt_mut() }
/// ```
///
/// The caller cannot require `Clone` of this evidence
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// struct Part;
/// struct Key(());
/// impl AttemptPart for Part {
///     type Error = core::fmt::Error;
///     type Continuation = ();
///     type Key = Key;
///     type Owner = ();
/// }
/// fn need<T: Clone>() {}
/// need::<Usage>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// struct Part;
/// struct Key(());
/// impl AttemptPart for Part {
///     type Error = core::fmt::Error;
///     type Continuation = ();
///     type Key = Key;
///     type Owner = ();
/// }
/// fn need<T: Clone>() {}
/// need::<AttemptError<Attempt<Part>>>();
/// ```
///
/// Each caller can recover the attempt as a whole
/// (´[DESIGN-sig:operation:attempt-part]´).
///
/// ```
/// use pn_operation_account::*;
/// fn recover<P: AttemptPart>(mut e: AttemptError<Attempt<P>>) -> Attempt<P> {
///     let _: &mut Attempt<P> = e.attempt_mut();
///     e.into_attempt()
/// }
/// ```
pub struct AttemptError<A>(Box<A>);

impl<A> AttemptError<A> {
    /// The retained attempt
    /// (´[DESIGN-sig:operation:attempt-part]´).
    #[must_use]
    pub fn attempt(&self) -> &A {
        &self.0
    }

    /// Borrow the whole retained attempt for writing
    /// (´[DESIGN-sig:operation:attempt-part]´).
    pub fn attempt_mut(&mut self) -> &mut A {
        &mut self.0
    }

    /// Recover the retained attempt
    /// (´[DESIGN-sig:operation:attempt-part]´).
    #[must_use]
    pub fn into_attempt(self) -> A {
        *self.0
    }
}

impl<A> fmt::Debug for AttemptError<A> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::unwritten((self, formatter))
    }
}

impl<P: AttemptPart> fmt::Display for AttemptError<Attempt<P>> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::unwritten((self.attempt(), formatter))
    }
}

impl<P: AttemptPart> core::error::Error for AttemptError<Attempt<P>> {}

#[cfg(test)]
mod tests {
    //! Loans of a retained question (´[DESIGN-sig:operation:attempt-part]´).

    use super::*;
    pub struct Key(());

    struct Part(u8);

    impl AttemptPart for Part {
        type Error = fmt::Error;
        type Continuation = ();
        type Key = Key;
        type Owner = ();
    }
    impl HasAcceptance for Part {
        type View<'a> = &'a u8;
        type Unmet<'a> = &'a u8;

        fn assess(&self) -> Result<Self::View<'_>, Self::Unmet<'_>> {
            if self.0 == 4 { Ok(&self.0) } else { Err(&self.0) }
        }
    }

    /// The stored decision lends the same operand in either branch.
    /// ´test:unit:shared-requirement-lends-both-decisions´
    #[test]
    fn shared_requirement_lends_both_decisions() {
        let mut a = cancelled();
        assert_eq!(a.require(), Ok(&4));
        a.part_mut(Key(())).0 = 7;
        assert_eq!(a.require(), Err(&7));
    }

    fn cancelled() -> Attempt<Part> {
        Attempt {
            part: Part(4),
            ending: Ending::UnfinishedCancellationObserved,
            usage: crate::usage::tests::cancelled_reading(),
            settlement: Settlement::NoneAcquired,
            secondary: vec![StopCause::SupplierViolation],
            findings: vec![crate::finding::tests::stored_finding()],
            marker: core::marker::PhantomData,
        }
    }

    /// A keyed change reaches the part recovered from its error.
    /// ´test:unit:keyed-change-reaches-the-recovered-part´
    #[test]
    fn keyed_change_reaches_the_recovered_part() {
        let mut saved = AttemptError(Box::new(cancelled()));
        assert_eq!(saved.attempt().deref().0, 4);
        assert_eq!(saved.attempt().ending(), &Ending::UnfinishedCancellationObserved);
        assert_eq!(saved.attempt().outcome(), None);
        assert_eq!(saved.attempt().secondary_causes(), &[StopCause::SupplierViolation]);
        saved.attempt_mut().part_mut(Key(())).0 = 7;
        let retained = saved.into_attempt();
        assert_eq!(retained.deref().0, 7);
        assert_eq!(retained.usage().schedule().registration(), Some((6, 2)));
        assert_eq!(retained.coverage().len(), 1);
        assert_eq!(retained.common_findings().len(), 1);
        assert_eq!(
            retained.common_findings()[0].judgment(),
            &crate::Judgment::Proposition("structure")
        );
        assert!(matches!(retained.settlement(), Settlement::NoneAcquired));
    }
}

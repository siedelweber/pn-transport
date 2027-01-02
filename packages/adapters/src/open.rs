//! Sessions returned by begin (´[DESIGN-sig:operation:erased-adapters]´).

use crate::Closed;

/// Session returned by begin with the author's selected close, if any (´[DESIGN-sig:operation:erased-adapters]´).
///
/// A further alternative may still owe a close (´[DESIGN-sig:operation:adapter-returns]´).
///
/// ```
/// use pn_adapters::OpenSession;
/// fn read(session: &OpenSession<(), (), ()>) -> u8 {
///     match session {
///         OpenSession::ConsumeClose(_) => 1,
///         OpenSession::RetainedClose(_) => 2,
///         OpenSession::Release(_) => 3,
///         _ => 4,
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_adapters::OpenSession;
/// fn read(session: &OpenSession<(), (), ()>) -> u8 {
///     match session {
///         OpenSession::ConsumeClose(_) => 1,
///         OpenSession::RetainedClose(_) => 2,
///         OpenSession::Release(_) => 3,
///     }
/// }
/// ```
///
/// ```
/// use pn_adapters::OpenSession;
/// let session: OpenSession<(), (), ()> = OpenSession::Release(Box::new(()));
/// let _borrowed = &session;
/// let _again = &session;
/// ```
///
/// ```compile_fail,E0382
/// use pn_adapters::OpenSession;
/// let session: OpenSession<(), (), ()> = OpenSession::Release(Box::new(()));
/// let moved = session;
/// let again = session;
/// ```
///
/// The session has neither kind of copy (´[DESIGN-verif:compatibility:public-held-value-contracts]´).
///
/// ```
/// use pn_adapters::OpenSession;
/// fn needs<T: Copy>() {}
/// needs::<&OpenSession<(), (), ()>>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_adapters::OpenSession;
/// fn needs<T: Copy>() {}
/// needs::<OpenSession<(), (), ()>>();
/// ```
///
/// ```
/// use pn_adapters::OpenSession;
/// fn needs<T: Clone>() {}
/// needs::<&OpenSession<(), (), ()>>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_adapters::OpenSession;
/// fn needs<T: Clone>() {}
/// needs::<OpenSession<(), (), ()>>();
/// ```
#[non_exhaustive]
pub enum OpenSession<C: ?Sized, R: ?Sized, N: ?Sized> {
    /// Close by value.
    ConsumeClose(Box<C>),
    /// Close in the caller's cell.
    RetainedClose(Box<R>),
    /// Drop without a close.
    Release(Box<N>),
}

/// Outcome of closing through a session cell (´[DESIGN-sig:operation:erased-adapters]´).
///
/// For an unfamiliar outcome the cell still shows whether a session remains.
/// A match outside this package needs a default (´[DESIGN-dec:compatibility:public-further-alternatives]´).
///
/// ```
/// use pn_adapters::SessionEnd;
/// fn remains(value: &SessionEnd<(), (), ()>) -> Option<bool> {
///     match value {
///         SessionEnd::Empty | SessionEnd::Released | SessionEnd::Consumed(_) => Some(false),
///         SessionEnd::Retained(_) => Some(true),
///         _ => None,
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_adapters::SessionEnd;
/// fn remains(value: &SessionEnd<(), (), ()>) -> Option<bool> {
///     match value {
///         SessionEnd::Empty | SessionEnd::Released | SessionEnd::Consumed(_) => Some(false),
///         SessionEnd::Retained(_) => Some(true),
///     }
/// }
/// ```
///
/// The outcome has neither kind of copy (´[DESIGN-verif:compatibility:public-held-value-contracts]´).
///
/// ```
/// use pn_adapters::SessionEnd;
/// fn needs<T: Copy>() {}
/// needs::<&SessionEnd<(), (), ()>>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_adapters::SessionEnd;
/// fn needs<T: Copy>() {}
/// needs::<SessionEnd<(), (), ()>>();
/// ```
///
/// ```
/// use pn_adapters::SessionEnd;
/// fn needs<T: Clone>() {}
/// needs::<&SessionEnd<(), (), ()>>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_adapters::SessionEnd;
/// fn needs<T: Clone>() {}
/// needs::<SessionEnd<(), (), ()>>();
/// ```
#[non_exhaustive]
#[must_use]
pub enum SessionEnd<R, T, F> {
    /// The cell held no session.
    Empty,
    /// Dropped without a closing call.
    Released,
    /// Close took the session out of the cell.
    Consumed(Result<Closed<R, T>, (F, Option<R>)>),
    /// Close left the session in the cell.
    Retained(Result<T, F>),
}

impl<C: ?Sized, R: ?Sized, N: ?Sized> core::fmt::Debug for OpenSession<C, R, N> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::unwritten((self, formatter))
    }
}

impl<R, T, F> core::fmt::Debug for SessionEnd<R, T, F> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::unwritten((self, formatter))
    }
}

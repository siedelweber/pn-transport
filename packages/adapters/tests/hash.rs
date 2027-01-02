//! Compile-only witnesses for typed and erased supplied hashes (´[DESIGN-sig:adapters:hash-binding]´).

use core::cell::Cell;
use core::fmt::Debug;
use pn_adapters::{ErasedHashBinding, HashBinding};
use pn_hash::protocol::{Algorithm, State};
use std::rc::Rc;
use std::sync::Arc;

struct LocalState(Rc<[u8]>);

impl State for LocalState {
    type Digest = Rc<[u8]>;
    type Failure = Rc<str>;

    fn write(&mut self, _: &[u8]) -> Result<(), Self::Failure> {
        Ok(())
    }

    fn finish(self) -> Result<Self::Digest, Self::Failure> {
        Ok(self.0)
    }
}

struct Borrowed<'a>(&'a u8);

impl Algorithm for Borrowed<'_> {
    type State = LocalState;

    fn start(&self) -> Result<LocalState, Rc<str>> {
        Ok(LocalState(Rc::from([*self.0])))
    }
}

struct Other;

impl Algorithm for Other {
    type State = LocalState;

    fn start(&self) -> Result<LocalState, Rc<str>> {
        Err("unavailable".into())
    }
}

struct Local(Cell<u8>);

impl Algorithm for Local {
    type State = LocalState;

    fn start(&self) -> Result<LocalState, Rc<str>> {
        Ok(LocalState(Rc::from([self.0.get()])))
    }
}

const fn shareable<T: Clone + Debug + Send + Sync>() {}

/// Both shareable forms support Send and Sync. Even local algorithms need no Clone or Debug.
/// ´test:integration:typed-and-hidden-meet-thread-bounds´
#[test]
fn typed_and_hidden_meet_thread_bounds() {
    const fn local<T: Clone + Debug>() {}
    shareable::<HashBinding<Borrowed<'_>>>();
    shareable::<ErasedHashBinding<'_>>();
    local::<HashBinding<Local>>();
}

/// Compile value, reference and shared owner declarations and mixed erasure without calling them.
/// ´test:integration:declarations-accept-values-and-loans´
#[test]
fn declarations_accept_values_and_loans() {
    fn forms<'a, A: Algorithm + Send + Sync + ?Sized + 'a>(loan: &'a A, owner: Arc<A>) -> [ErasedHashBinding<'a>; 2] {
        let borrowed: HashBinding<&A> = HashBinding::declare("loan", 1, loan);
        let shared: HashBinding<Arc<A>> = HashBinding::declare("owner", 1, owner);
        [borrowed.erase(), shared.erase()]
    }

    fn group(byte: &u8) -> [ErasedHashBinding<'_>; 2] {
        let typed = HashBinding::declare("borrowed", 1, Borrowed(byte));
        let other = HashBinding::declare("other", 1, Other);
        let hidden = typed.clone().erase();
        [hidden, other.erase()]
    }

    fn local(value: Local) -> HashBinding<Local> {
        HashBinding::declare("local", 1, value)
    }

    type Object<'a> = dyn Algorithm<State = LocalState> + Send + Sync + 'a;
    const fn accepts<T: Copy>(_: T) {}
    accepts(forms::<Object<'_>>);
    accepts(group);
    accepts(local);
}

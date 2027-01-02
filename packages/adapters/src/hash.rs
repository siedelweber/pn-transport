//! Declarations of supplied byte algorithms (´[DESIGN-dec:adapters:supplied-hash]´).

use core::fmt;
use pn_hash::protocol::Algorithm;
use pn_operation_account::SupplierPublication;
use std::collections::LinkedList;
use std::sync::Arc;

/// A byte algorithm with its declared identifier and digest width
/// (´[DESIGN-sig:adapters:hash-binding]´).
///
/// Clones share the algorithm even when the algorithm cannot be cloned.
/// The binding can move between threads and be shared when the algorithm is
/// Send and Sync (´[DESIGN-dec:compatibility:public-thread-promises]´).
///
/// Both forms leave hashing to the use of the declaration
/// (´[DESIGN-sig:adapters:hash-binding]´).
///
/// ```no_run
/// use pn_adapters::HashBinding;
/// use pn_hash::protocol::Algorithm;
/// fn describe<A: Algorithm>(algorithm: A) -> HashBinding<A> {
///     HashBinding::declare("sample", 4, algorithm)
/// }
/// ```
///
/// ```compile_fail,E0599
/// use pn_adapters::HashBinding;
/// use pn_hash::protocol::Algorithm;
/// fn describe<A: Algorithm>(algorithm: A) -> HashBinding<A> {
///     let binding = HashBinding::declare("sample", 4, algorithm);
///     binding.digest(b"input");
///     binding
/// }
/// ```
///
/// Moving a typed binding between threads requires both Send and Sync of its algorithm
/// (´[DESIGN-sig:adapters:hash-binding]´) (´[DESIGN-dec:compatibility:public-thread-promises]´).
///
/// ```
/// use pn_adapters::HashBinding;
/// use pn_hash::protocol::Algorithm;
/// struct Keyed<A>(A, u8);
/// impl<A: Algorithm> Algorithm for Keyed<A> {
///     type State = A::State;
///     fn start(&self) -> Result<Self::State, <Self::State as pn_hash::protocol::State>::Failure> {
///         self.0.start()
///     }
/// }
/// fn mobile<T: Send>() {}
/// fn check<A: Algorithm + Send + Sync>() {
///     mobile::<Keyed<A>>();
///     mobile::<HashBinding<Keyed<A>>>();
/// }
/// ```
///
/// ```compile_fail,E0277
/// use pn_adapters::HashBinding;
/// use pn_hash::protocol::Algorithm;
/// use core::cell::Cell;
/// struct Keyed<A>(A, Cell<u8>);
/// impl<A: Algorithm> Algorithm for Keyed<A> {
///     type State = A::State;
///     fn start(&self) -> Result<Self::State, <Self::State as pn_hash::protocol::State>::Failure> {
///         self.0.start()
///     }
/// }
/// fn mobile<T: Send>() {}
/// fn check<A: Algorithm + Send + Sync>() {
///     mobile::<Keyed<A>>();
///     mobile::<HashBinding<Keyed<A>>>();
/// }
/// ```
///
/// Erasure requires an algorithm that is both Send and Sync (´[DESIGN-sig:adapters:hash-binding]´).
///
/// ```
/// use pn_adapters::{ErasedHashBinding, HashBinding};
/// use pn_hash::protocol::Algorithm;
/// fn hide<'a, A: Algorithm + Send + Sync + 'a>(binding: HashBinding<A>) -> ErasedHashBinding<'a> {
///     binding.erase()
/// }
/// ```
///
/// ```compile_fail,E0277
/// use pn_adapters::{ErasedHashBinding, HashBinding};
/// use pn_hash::protocol::Algorithm;
/// fn hide<'a, A: Algorithm + Send + 'a>(binding: HashBinding<A>) -> ErasedHashBinding<'a> {
///     binding.erase()
/// }
/// ```
///
/// ```compile_fail,E0277
/// use pn_adapters::{ErasedHashBinding, HashBinding};
/// use pn_hash::protocol::Algorithm;
/// fn hide<'a, A: Algorithm + Sync + 'a>(binding: HashBinding<A>) -> ErasedHashBinding<'a> {
///     binding.erase()
/// }
/// ```
///
/// The erased binding keeps the lifetime of the algorithm's loans (´[DESIGN-sig:adapters:hash-binding]´).
///
/// ```
/// use pn_adapters::{ErasedHashBinding, HashBinding};
/// use pn_hash::protocol::Algorithm;
/// fn hide<A: Algorithm + Send + Sync + 'static>(algorithm: A) -> ErasedHashBinding<'static> {
///     HashBinding::declare("sample", 4, algorithm).erase()
/// }
/// ```
///
/// ```compile_fail,E0515
/// use pn_adapters::{ErasedHashBinding, HashBinding};
/// use pn_hash::protocol::Algorithm;
/// fn hide<A: Algorithm + Send + Sync + 'static>(algorithm: A) -> ErasedHashBinding<'static> {
///     HashBinding::declare("sample", 4, &algorithm).erase()
/// }
/// ```
///
/// Cloning is explicit and the binding offers no equality
/// (´[DESIGN-dec:compatibility:public-offered-traits]´) (´[DESIGN-sig:adapters:hash-binding]´).
///
/// ```
/// use pn_adapters::HashBinding;
/// use pn_hash::protocol::Algorithm;
/// fn pair<A: Algorithm + Copy + Eq>(binding: HashBinding<A>) -> (HashBinding<A>, HashBinding<A>) {
///     (binding.clone(), binding)
/// }
/// ```
///
/// ```compile_fail,E0382
/// use pn_adapters::HashBinding;
/// use pn_hash::protocol::Algorithm;
/// fn pair<A: Algorithm + Copy + Eq>(binding: HashBinding<A>) -> (HashBinding<A>, HashBinding<A>) {
///     (binding, binding)
/// }
/// ```
///
/// ```compile_fail,E0369
/// use pn_adapters::HashBinding;
/// use pn_hash::protocol::Algorithm;
/// fn pair<A: Algorithm + Copy + Eq>(binding: HashBinding<A>) -> (HashBinding<A>, HashBinding<A>) {
///     let other = binding.clone();
///     let _equal = binding == other;
///     (binding, other)
/// }
/// ```
/// The type itself requires the byte protocol
/// (´[DESIGN-sig:adapters:hash-binding]´).
///
/// ```
/// use pn_adapters::HashBinding;
/// use pn_hash::protocol::Algorithm;
/// fn keep<A: Algorithm>(value: HashBinding<A>) -> HashBinding<A> { value }
/// ```
///
/// ```compile_fail,E0277
/// use pn_adapters::HashBinding;
/// fn keep(value: HashBinding<()>) -> HashBinding<()> { value }
/// ```
///
/// Moving also requires Send where the algorithm already has Sync
/// (´[DESIGN-sig:adapters:hash-binding]´) (´[DESIGN-dec:compatibility:public-thread-promises]´).
///
/// ```
/// use pn_adapters::HashBinding;
/// use pn_hash::protocol::Algorithm;
/// struct Shared<A>(A, u8);
/// impl<A: Algorithm> Algorithm for Shared<A> {
///     type State = A::State;
///     fn start(&self) -> Result<Self::State, <Self::State as pn_hash::protocol::State>::Failure> {
///         self.0.start()
///     }
/// }
/// fn mobile<T: Send>() {}
/// fn share<T: Sync>() {}
/// fn check<A: Algorithm + Send + Sync>() {
///     share::<Shared<A>>();
///     mobile::<HashBinding<Shared<A>>>();
/// }
/// ```
///
/// ```compile_fail,E0277
/// use pn_adapters::HashBinding;
/// use pn_hash::protocol::Algorithm;
/// struct Shared<A>(A, std::sync::MutexGuard<'static, ()>);
/// impl<A: Algorithm> Algorithm for Shared<A> {
///     type State = A::State;
///     fn start(&self) -> Result<Self::State, <Self::State as pn_hash::protocol::State>::Failure> {
///         self.0.start()
///     }
/// }
/// fn mobile<T: Send>() {}
/// fn share<T: Sync>() {}
/// fn check<A: Algorithm + Send + Sync>() {
///     share::<Shared<A>>();
///     mobile::<HashBinding<Shared<A>>>();
/// }
/// ```
pub struct HashBinding<A: Algorithm> {
    identifier: &'static str,
    width: u64,
    algorithm: Arc<A>,
    publication: Option<SupplierPublication>,
    vectors: &'static [(&'static [u8], &'static [u8])],
    // Justified: Each append links one record without moving earlier records (´[DESIGN-dec:operation:description]´).
    #[expect(clippy::linkedlist, reason = "A growing array can copy earlier records on append")]
    evidence: LinkedList<&'static [u8]>,
}

impl<A: Algorithm> HashBinding<A> {
    /// Declares an algorithm and its digest width in octets without checking the operands
    /// (´[DESIGN-sig:adapters:hash-binding]´).
    #[must_use]
    pub fn declare(identifier: &'static str, width: u64, algorithm: A) -> Self {
        Self {
            identifier,
            width,
            algorithm: Arc::new(algorithm),
            publication: None,
            vectors: &[],
            evidence: LinkedList::new(),
        }
    }

    /// Sets the supplier publication, replacing any previous one
    /// (´[DESIGN-sig:adapters:hash-binding]´) (´[DESIGN-sig:adapters:supplier-publication]´).
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    #[must_use]
    pub fn publication(mut self, publication: SupplierPublication) -> Self {
        self.publication = Some(publication);
        self
    }

    /// Sets the input and expected digest pairs, replacing any previous collection
    /// (´[DESIGN-sig:adapters:hash-binding]´).
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    #[must_use]
    pub fn vectors(mut self, vectors: &'static [(&'static [u8], &'static [u8])]) -> Self {
        self.vectors = vectors;
        self
    }

    /// Adds one declaration record after all earlier records
    /// (´[DESIGN-sig:adapters:hash-binding]´).
    ///
    /// ```no_run
    /// use pn_adapters::{HashBinding, operation::SupplierPublication};
    /// use pn_hash::protocol::Algorithm;
    /// fn supply<A: Algorithm>(algorithm: A, publication: SupplierPublication) -> HashBinding<A> {
    ///     HashBinding::declare("sample", 1, algorithm)
    ///         .publication(publication)
    ///         .vectors(&[(b"input", b"x")])
    ///         .evidence(b"first")
    ///         .evidence(b"second")
    /// }
    /// ```
    #[must_use]
    pub fn evidence(mut self, octets: &'static [u8]) -> Self {
        self.evidence.push_back(octets);
        self
    }

    /// Hides the algorithm type while keeping the declaration and its association
    /// (´[DESIGN-sig:adapters:hash-binding]´).
    #[must_use]
    pub fn erase<'a>(self) -> ErasedHashBinding<'a>
    where
        A: Send + Sync + 'a,
    {
        ErasedHashBinding {
            identifier: self.identifier,
            width: self.width,
            algorithm: self.algorithm,
            publication: self.publication,
            vectors: self.vectors,
            evidence: self.evidence,
        }
    }
}

impl<A: Algorithm> Clone for HashBinding<A> {
    fn clone(&self) -> Self {
        Self {
            identifier: self.identifier,
            width: self.width,
            algorithm: Arc::clone(&self.algorithm),
            publication: self.publication.clone(),
            vectors: self.vectors,
            evidence: self.evidence.clone(),
        }
    }
}

impl<A: Algorithm> fmt::Debug for HashBinding<A> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::unwritten((self, formatter))
    }
}

/// A shareable declaration that hides its algorithm's type
/// (´[DESIGN-sig:adapters:hash-binding]´).
///
/// Only the typed binding can add operands. Erasure fixes the declaration as it stands
/// (´[DESIGN-sig:adapters:hash-binding]´).
///
/// ```no_run
/// use pn_adapters::{ErasedHashBinding, HashBinding};
/// use pn_hash::protocol::Algorithm;
/// fn bind<'a, A: Algorithm + Send + Sync + 'a>(algorithm: A) -> ErasedHashBinding<'a> {
///     HashBinding::declare("sample", 4, algorithm).erase()
/// }
/// ```
///
/// ```compile_fail,E0599
/// use pn_adapters::ErasedHashBinding;
/// use pn_hash::protocol::Algorithm;
/// fn bind<'a, A: Algorithm + Send + Sync + 'a>(algorithm: A) -> ErasedHashBinding<'a> {
///     ErasedHashBinding::declare("sample", 4, algorithm)
/// }
/// ```
///
/// ```
/// use pn_adapters::HashBinding;
/// use pn_hash::protocol::Algorithm;
/// use pn_operation_account::SupplierPublication;
/// fn extend<A: Algorithm>(binding: HashBinding<A>, record: SupplierPublication) {
///     let _extended = binding.publication(record);
/// }
/// ```
///
/// ```compile_fail,E0599
/// use pn_adapters::ErasedHashBinding;
/// use pn_operation_account::SupplierPublication;
/// fn extend<'a>(binding: ErasedHashBinding<'a>, record: SupplierPublication) {
///     let _extended = binding.publication(record);
/// }
/// ```
///
/// ```
/// use pn_adapters::HashBinding;
/// use pn_hash::protocol::Algorithm;
/// fn extend<A: Algorithm>(binding: HashBinding<A>) {
///     let _extended = binding.vectors(&[(b"input", b"x")]);
/// }
/// ```
///
/// ```compile_fail,E0599
/// use pn_adapters::ErasedHashBinding;
/// fn extend<'a>(binding: ErasedHashBinding<'a>) {
///     let _extended = binding.vectors(&[(b"input", b"x")]);
/// }
/// ```
///
/// ```
/// use pn_adapters::HashBinding;
/// use pn_hash::protocol::Algorithm;
/// fn extend<A: Algorithm>(binding: HashBinding<A>) {
///     let _extended = binding.evidence(b"record");
/// }
/// ```
///
/// ```compile_fail,E0599
/// use pn_adapters::ErasedHashBinding;
/// fn extend<'a>(binding: ErasedHashBinding<'a>) {
///     let _extended = binding.evidence(b"record");
/// }
/// ```
///
/// Like the typed binding, it offers no digest call (´[DESIGN-sig:adapters:hash-binding]´).
///
/// ```
/// use pn_adapters::ErasedHashBinding;
/// fn retain(binding: ErasedHashBinding<'_>) -> ErasedHashBinding<'_> {
///     binding.clone()
/// }
/// ```
///
/// ```compile_fail,E0599
/// use pn_adapters::ErasedHashBinding;
/// fn retain(binding: ErasedHashBinding<'_>) -> ErasedHashBinding<'_> {
///     binding.digest(b"input");
///     binding.clone()
/// }
/// ```
///
/// Cloning is explicit and the binding offers no equality
/// (´[DESIGN-dec:compatibility:public-offered-traits]´) (´[DESIGN-sig:adapters:hash-binding]´).
///
/// ```
/// use pn_adapters::ErasedHashBinding;
/// fn pair<'a>(binding: ErasedHashBinding<'a>) -> (ErasedHashBinding<'a>, ErasedHashBinding<'a>) {
///     (binding.clone(), binding)
/// }
/// ```
///
/// ```compile_fail,E0382
/// use pn_adapters::ErasedHashBinding;
/// fn pair<'a>(binding: ErasedHashBinding<'a>) -> (ErasedHashBinding<'a>, ErasedHashBinding<'a>) {
///     (binding, binding)
/// }
/// ```
///
/// ```compile_fail,E0369
/// use pn_adapters::ErasedHashBinding;
/// fn pair<'a>(binding: ErasedHashBinding<'a>) -> (ErasedHashBinding<'a>, ErasedHashBinding<'a>) {
///     let other = binding.clone();
///     let _equal = binding == other;
///     (binding, other)
/// }
/// ```
#[derive(Clone)]
// Justified: The storage tests inspect the operands while naming has no reader yet.
#[cfg_attr(not(test), expect(dead_code, reason = "Only tests read the hidden declaration"))]
pub struct ErasedHashBinding<'a> {
    identifier: &'static str,
    width: u64,
    algorithm: Arc<dyn HiddenBinding + Send + Sync + 'a>,
    publication: Option<SupplierPublication>,
    vectors: &'static [(&'static [u8], &'static [u8])],
    // Justified: Each append links one record without moving earlier records (´[DESIGN-dec:operation:description]´).
    #[expect(clippy::linkedlist, reason = "A growing array can copy earlier records on append")]
    evidence: LinkedList<&'static [u8]>,
}

trait HiddenBinding {}

impl<A: Algorithm> HiddenBinding for A {}

impl fmt::Debug for ErasedHashBinding<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::unwritten((self, formatter))
    }
}

#[cfg(test)]
mod tests {
    //! Stored declarations and author call counts through erasure (´[DESIGN-sig:adapters:hash-binding]´).
    use super::*;
    use pn_hash::protocol::State;
    use pn_operation_account::{CostFormula, Natural};
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[derive(Default)]
    struct Example {
        starts: Arc<AtomicUsize>,
        copies: Arc<AtomicUsize>,
    }

    impl Clone for Example {
        fn clone(&self) -> Self {
            self.copies.fetch_add(1, Ordering::Relaxed);
            Self {
                starts: Arc::clone(&self.starts),
                copies: Arc::clone(&self.copies),
            }
        }
    }

    impl Algorithm for Example {
        type State = Self;

        fn start(&self) -> Result<Self, &'static str> {
            self.starts.fetch_add(1, Ordering::Relaxed);
            Err("unavailable")
        }
    }

    impl State for Example {
        type Digest = [u8; 1];
        type Failure = &'static str;

        fn write(&mut self, _: &[u8]) -> Result<(), Self::Failure> {
            Err("unavailable")
        }

        fn finish(self) -> Result<Self::Digest, Self::Failure> {
            Err("unavailable")
        }
    }

    fn binding() -> HashBinding<Example> {
        HashBinding::declare("sample", 1, Example::default())
    }

    /// Every operand survives copying and erasure without starting or cloning the algorithm.
    /// A direct start and a qualified author Clone show that both counters record calls.
    /// ´test:unit:declarations-preserve-operands-without-author-calls´
    #[test]
    fn declarations_preserve_operands_without_author_calls() {
        let algorithm = Example::default();
        let starts = Arc::clone(&algorithm.starts);
        let copies = Arc::clone(&algorithm.copies);
        let initial = HashBinding::declare("sample", 0, algorithm);
        assert_eq!(initial.identifier, "sample", "declared identifier");
        assert_eq!(initial.width, 0, "unchecked width");
        assert!(initial.publication.is_none(), "no initial publication");
        assert!(initial.vectors.is_empty(), "no initial pairs");
        assert!(initial.evidence.is_empty(), "no initial records");
        let cost = CostFormula::constant(Natural::from(1_u64));
        let publication = SupplierPublication::new("first", "all", cost);
        let expected = format!("{:?}", Some(publication.clone()));
        let typed = initial
            .publication(publication.clone())
            .evidence(b"a")
            .vectors(&[(b"x", b"yz")])
            .evidence(b"b")
            .publication(publication)
            .evidence(b"a");
        let records = [b"a".as_slice(), b"b".as_slice(), b"a".as_slice()];
        let pairs = [(b"x".as_slice(), b"yz".as_slice())];
        let copy = typed.clone();
        assert!(Arc::ptr_eq(&typed.algorithm, &copy.algorithm), "same typed algorithm");
        for value in [&typed, &copy] {
            assert_eq!(value.identifier, "sample", "typed identifier");
            assert_eq!(value.width, 0, "typed width");
            assert_eq!(value.vectors, pairs, "typed pairs");
            assert!(value.evidence.iter().copied().eq(records), "typed record order");
            assert_eq!(format!("{:?}", value.publication), expected, "typed publication");
        }
        let owner: Arc<dyn HiddenBinding + Send + Sync> = typed.algorithm.clone();
        let erased = copy.erase();
        let other = erased.clone();
        for value in [&erased, &other] {
            assert!(Arc::ptr_eq(&owner, &value.algorithm), "same hidden algorithm");
            assert_eq!(value.identifier, "sample", "hidden identifier");
            assert_eq!(value.width, 0, "hidden width");
            assert_eq!(value.vectors, pairs, "hidden pairs");
            assert!(value.evidence.iter().copied().eq(records), "hidden record order");
            assert_eq!(format!("{:?}", value.publication), expected, "hidden publication");
        }
        assert_eq!(starts.load(Ordering::Relaxed), 0, "starts during storage");
        assert_eq!(copies.load(Ordering::Relaxed), 0, "algorithm copies during storage");
        assert!(typed.algorithm.as_ref().start().is_err(), "direct start fails");
        drop(Example::clone(&typed.algorithm));
        assert_eq!(starts.load(Ordering::Relaxed), 1, "direct start counted");
        assert_eq!(copies.load(Ordering::Relaxed), 1, "direct copy counted");
    }

    /// The last collection replaces the first even with a different digest width or no pairs.
    /// ´test:unit:later-vectors-replace-first´
    #[test]
    fn later_vectors_replace_first() {
        let first = binding().evidence(b"kept").vectors(&[(b"x", b"a")]);
        assert_eq!(first.vectors, &[(b"x".as_slice(), b"a".as_slice())], "first collection");
        let next = first.vectors(&[(b"y", b"bc")]);
        assert_eq!(
            next.vectors,
            &[(b"y".as_slice(), b"bc".as_slice())],
            "replacement with a different digest width"
        );
        let empty = next.vectors(&[]);
        assert!(
            empty.evidence.iter().copied().eq([b"kept".as_slice()]),
            "vectors preserve records"
        );
        assert!(empty.vectors.is_empty(), "empty replacement");
    }

    /// The second publication replaces the first, including its cost identity and domain.
    /// ´test:unit:later-publication-replaces-first´
    #[test]
    fn later_publication_replaces_first() {
        let cost = CostFormula::constant(Natural::from(1_u64));
        let first = SupplierPublication::new("first", "all", cost.clone());
        let second = SupplierPublication::new("second", "empty", cost);
        assert_ne!(format!("{first:?}"), format!("{second:?}"), "distinct declaration texts");
        let initial = binding().vectors(&[(b"x", b"a")]).publication(first.clone());
        assert_eq!(
            format!("{:?}", initial.publication),
            format!("{:?}", Some(first)),
            "first publication"
        );
        let later = initial.publication(second.clone());
        assert_eq!(
            later.vectors,
            &[(b"x".as_slice(), b"a".as_slice())],
            "publication preserves pairs"
        );
        assert_eq!(
            format!("{:?}", later.publication),
            format!("{:?}", Some(second)),
            "replacement publication"
        );
    }
}

//! hash protocol test controls.

use pn_hash::{ByteAlgorithm, ByteHashState, Hash, Hasher};

mod supplied {
    //! The algorithms here belong to these tests alone. They exercise dispatch and failure text.
    //! They compute no library digest.
    //!
    //! External checks of loans, failures and calls through a test trait that hides the state
    //! (´[DESIGN-sig:adapters:hash-binding]´)
    //! (´[DESIGN-sig:composition:naming-byte-protocol]´)
    //! (´[DESIGN-dec:composition:naming-hash-state]´).

    use core::convert::Infallible;
    use pn_hash::protocol::{Algorithm, State};
    use std::rc::Rc;
    use std::sync::Arc;

    struct Declined;

    impl State for Declined {
        type Digest = Vec<u8>;
        type Failure = &'static str;

        fn write(&mut self, _: &[u8]) -> Result<(), Self::Failure> {
            Err("append")
        }

        fn finish(self) -> Result<Self::Digest, Self::Failure> {
            Err("finish")
        }
    }

    /// ´test:integration:write-and-finish-return-their-declared-failures´
    #[test]
    fn write_and_finish_return_their_declared_failures() {
        assert_eq!(
            Declined.write(&[]),
            Err("append"),
            "append failure (´[DESIGN-dec:composition:naming-hash-state]´)"
        );
        assert_eq!(
            Declined.finish(),
            Err("finish"),
            "finish failure (´[DESIGN-dec:composition:naming-hash-state]´)"
        );
    }

    struct Borrowed<'a>(&'a Rc<[u8; 3]>);
    struct Held<'a>(&'a Rc<[u8; 3]>);

    impl<'a> Algorithm for Borrowed<'a> {
        type State = Held<'a>;

        fn start(&self) -> Result<Self::State, Infallible> {
            Ok(Held(self.0))
        }
    }

    impl State for Held<'_> {
        type Digest = [u8; 3];
        type Failure = Infallible;

        fn write(&mut self, _: &[u8]) -> Result<(), Infallible> {
            Ok(())
        }

        fn finish(self) -> Result<Self::Digest, Infallible> {
            Ok(**self.0)
        }
    }

    /// ´test:integration:two-states-keep-the-original-loan-after-the-algorithm-leaves-scope´
    #[test]
    fn two_states_keep_the_original_loan_after_the_algorithm_leaves_scope() -> Result<(), Infallible> {
        let data = Rc::new([2, 4, 6]);
        let (first, mut second) = {
            let algorithm = Borrowed(&data);
            (algorithm.start()?, algorithm.start()?)
        };
        second.write(&[])?;
        assert_eq!(
            first.finish()?,
            [2, 4, 6],
            "first loan (´[DESIGN-sig:composition:naming-byte-protocol]´)"
        );
        assert_eq!(
            second.finish()?,
            [2, 4, 6],
            "second loan (´[DESIGN-sig:composition:naming-byte-protocol]´)"
        );
        Ok(())
    }

    trait Hidden {
        fn run(&self, parts: &[&[u8]]) -> Result<Vec<u8>, String>;
    }

    impl<A: Algorithm> Hidden for A {
        fn run(&self, parts: &[&[u8]]) -> Result<Vec<u8>, String> {
            let mut state = self.start().map_err(|error| error.to_string())?;
            for part in parts {
                state.write(part).map_err(|error| error.to_string())?;
            }
            let digest = state.finish().map_err(|error| error.to_string())?;
            Ok(digest.as_ref().to_vec())
        }
    }

    struct RejectStart;
    struct RejectAppend;

    impl Algorithm for RejectStart {
        type State = Declined;

        fn start(&self) -> Result<Declined, &'static str> {
            Err("start")
        }
    }

    impl Algorithm for RejectAppend {
        type State = Declined;

        fn start(&self) -> Result<Declined, &'static str> {
            Ok(Declined)
        }
    }

    /// ´test:integration:hidden-calls-preserve-start-and-append-text´
    #[test]
    fn hidden_calls_preserve_start_and_append_text() {
        let cases: [(&dyn Hidden, &str); 2] = [(&RejectStart, "start"), (&RejectAppend, "append")];
        for (algorithm, stage) in cases {
            assert_eq!(
                algorithm.run(&[b"abc"]),
                Err(stage.to_owned()),
                "{stage} text (´[DESIGN-dec:composition:naming-hash-state]´)"
            );
        }
    }

    struct Prefix<'a>(&'a [u8]);
    struct Collected(Vec<u8>);

    impl Algorithm for Prefix<'_> {
        type State = Collected;

        fn start(&self) -> Result<Collected, Infallible> {
            Ok(Collected(self.0.to_vec()))
        }
    }

    impl State for Collected {
        type Digest = Vec<u8>;
        type Failure = Infallible;

        fn write(&mut self, bytes: &[u8]) -> Result<(), Infallible> {
            self.0.extend_from_slice(bytes);
            Ok(())
        }

        fn finish(self) -> Result<Self::Digest, Infallible> {
            Ok(self.0)
        }
    }

    struct Last;
    struct Tail(Option<u8>);

    impl Algorithm for Last {
        type State = Tail;

        fn start(&self) -> Result<Tail, &'static str> {
            Ok(Tail(None))
        }
    }

    impl State for Tail {
        type Digest = [u8; 1];
        type Failure = &'static str;

        fn write(&mut self, bytes: &[u8]) -> Result<(), Self::Failure> {
            if let Some(&last) = bytes.last() {
                self.0 = Some(last);
            }
            Ok(())
        }

        fn finish(self) -> Result<Self::Digest, Self::Failure> {
            self.0.map(|last| [last]).ok_or("empty input")
        }
    }

    /// ´test:integration:one-collection-runs-two-algorithms-with-different-states´
    #[test]
    fn one_collection_runs_two_algorithms_with_different_states() {
        let prefix = [7, 9];
        let algorithms: [Arc<dyn Hidden + Send + Sync + '_>; 2] = [Arc::new(Prefix(&prefix)), Arc::new(Last)];
        for (algorithm, expected) in algorithms.iter().zip([vec![7, 9, 2, 4, 6], vec![6]]) {
            assert_eq!(
                algorithm.run(&[&[2, 4], &[], &[6]]),
                Ok(expected),
                "held parts through one interface (´[DESIGN-sig:adapters:hash-binding]´)"
            );
        }
    }
}

#[derive(Debug)]
struct OutsideFnv;

#[derive(Debug)]
struct OutsideFnvState(u64);

fn infallible<T>(result: Result<T, core::convert::Infallible>) -> T {
    match result {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

impl ByteAlgorithm for OutsideFnv {
    type Digest = [u8; 8];
    type Error = core::convert::Infallible;
    type State = OutsideFnvState;
    const ID: &'static str = "org.example.test.fnv1a64";
    const OUTPUT_LEN: usize = 8;

    fn start() -> Result<Self::State, Self::Error> {
        Ok(OutsideFnvState(0xcbf2_9ce4_8422_2325))
    }
}

impl ByteHashState for OutsideFnvState {
    type Digest = [u8; 8];
    type Error = core::convert::Infallible;

    fn write(&mut self, bytes: &[u8]) -> Result<(), Self::Error> {
        for &byte in bytes {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
        Ok(())
    }

    fn finish(self) -> Result<Self::Digest, Self::Error> {
        Ok(self.0.to_be_bytes())
    }
}

/// ´test:integration:outside-width´
#[test]
fn outside_width() {
    use pn_transport_test_fixtures::{Expected, names};

    assert_eq!(OutsideFnv::ID, "org.example.test.fnv1a64");
    assert_eq!(OutsideFnv::OUTPUT_LEN, 8);
    let rows = names::vectors();
    assert_eq!(rows.len(), 3);
    for row in rows {
        assert_eq!(row.identifier, OutsideFnv::ID);
        assert!(matches!(row.expected, Expected::Bytes(_)));
        let Expected::Bytes(expected) = row.expected else {
            return;
        };
        let mut whole = infallible(OutsideFnv::start());
        infallible(whole.write(row.input));
        assert_eq!(infallible(whole.finish()), expected);

        let midpoint = row.input.len() / 2;
        let mut split = infallible(OutsideFnv::start());
        infallible(split.write(&row.input[..midpoint]));
        infallible(split.write(&[]));
        infallible(split.write(&row.input[midpoint..]));
        assert_eq!(infallible(split.finish()), expected);
    }
}

struct Bytes(Vec<u8>);

impl Hash for Bytes {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write(&self.0);
    }
}

impl std::hash::Hash for Bytes {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        state.write(&[9]);
    }
}

#[derive(Default)]
struct Recording(Vec<u8>);

impl Hasher for Recording {
    fn write(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }

    fn finish(&self) -> [u8; 32] {
        [0; 32]
    }
}

impl std::hash::Hasher for Recording {
    fn write(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }

    fn finish(&self) -> u64 {
        0
    }
}

/// ´test:integration:dual-hash-traits´
#[test]
fn dual_hash_traits() {
    let value = Bytes(vec![1, 2, 3]);
    let mut mirror = Recording::default();
    Hash::hash(&value, &mut mirror);
    assert_eq!(mirror.0, [1, 2, 3]);
    let mut standard = Recording::default();
    std::hash::Hash::hash(&value, &mut standard);
    assert_eq!(standard.0, [9]);
}

#[cfg(feature = "blake3")]
/// # Panics
///
/// Panics only if a remainder below 251 cannot fit in `u8`, which arithmetic cannot arrange.
/// ´test:integration:chunks-and-finish´
#[test]
fn chunks_and_finish() {
    use pn_hash::Blake3Hasher;

    let input: Vec<u8> = (0..2049)
        .map(|i| u8::try_from(i % 251).expect("a remainder below 251 fits in u8"))
        .collect();
    let mut whole = Blake3Hasher::new();
    whole.write(&input[..2048]);
    // The authors' ordinary-mode rows 2048 and 2049, pinned in tests/ordinary_vectors.rs.
    let first = [
        231, 118, 182, 2, 140, 124, 210, 42, 77, 11, 161, 130, 168, 191, 98, 32, 93, 46, 245, 118, 70, 126, 131, 142, 214, 242,
        82, 155, 133, 251, 162, 74,
    ];
    assert_eq!(whole.finish(), first);
    assert_eq!(whole.finish(), first);
    whole.write(&input[2048..]);
    let appended = [
        95, 77, 114, 244, 13, 122, 95, 130, 177, 92, 162, 178, 228, 75, 29, 227, 194, 239, 134, 196, 38, 201, 92, 26, 240, 182,
        135, 149, 34, 86, 48, 48,
    ];
    assert_eq!(whole.finish(), appended);
    let mut split = Blake3Hasher::new();
    for chunk in input.chunks(137) {
        split.write(chunk);
    }
    assert_eq!(split.finish(), appended);
}

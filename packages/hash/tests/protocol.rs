//! hash protocol test controls.

use pn_hash::{ByteAlgorithm, ByteHashState, Hash, Hasher};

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

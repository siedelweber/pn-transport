//! hash ordinary vectors test controls.

#![cfg(feature = "blake3")]

use pn_hash::{Blake3Algorithm, Blake3Hasher, ByteAlgorithm, ByteHashState, Hasher};
use std::fmt::Write as _;

// BLAKE3 authors' ordinary-mode vectors at public source revision
// 282d06646f0f47d90091e3413d0be2ba5bee3b1e, test_vectors/test_vectors.json.
// Each input byte at position i is i modulo 251; rows use the first 32 output bytes.
const ROWS: &[(usize, [u8; 32])] = &[
    (
        0,
        [
            175, 19, 73, 185, 245, 249, 161, 166, 160, 64, 77, 234, 54, 220, 201, 73, 155, 203, 37, 201, 173, 193, 18, 183, 204,
            154, 147, 202, 228, 31, 50, 98,
        ],
    ),
    (
        1,
        [
            45, 58, 222, 223, 241, 27, 97, 241, 76, 136, 110, 53, 175, 160, 54, 115, 109, 205, 135, 167, 77, 39, 181, 193, 81, 2,
            37, 208, 245, 146, 226, 19,
        ],
    ),
    (
        2048,
        [
            231, 118, 182, 2, 140, 124, 210, 42, 77, 11, 161, 130, 168, 191, 98, 32, 93, 46, 245, 118, 70, 126, 131, 142, 214,
            242, 82, 155, 133, 251, 162, 74,
        ],
    ),
    (
        2049,
        [
            95, 77, 114, 244, 13, 122, 95, 130, 177, 92, 162, 178, 228, 75, 29, 227, 194, 239, 134, 196, 38, 201, 92, 26, 240,
            182, 135, 149, 34, 86, 48, 48,
        ],
    ),
];

/// # Panics
///
/// Panics only if a remainder below 251 cannot fit in `u8`, which arithmetic cannot arrange.
/// ´test:integration:ordinary-authors-vectors´
#[test]
fn ordinary_authors_vectors() {
    for &(length, expected) in ROWS {
        let input: Vec<u8> = (0..length)
            .map(|i| u8::try_from(i % 251).expect("a remainder below 251 fits in u8"))
            .collect();
        let mut hasher = Blake3Hasher::new();
        hasher.write(&input);
        assert_eq!(hasher.finish(), expected, "input length {length}");
    }
}

fn infallible<T>(result: Result<T, core::convert::Infallible>) -> T {
    match result {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

fn protocol_result(input: &[u8], partition: usize, empty_write: bool) -> [u8; 32] {
    let mut state = infallible(Blake3Algorithm::start());
    if partition == 0 {
        if !input.is_empty() {
            infallible(state.write(input));
        }
    } else {
        for chunk in input.chunks(partition) {
            infallible(state.write(chunk));
        }
    }
    if empty_write {
        infallible(state.write(&[]));
    }
    infallible(state.finish())
}

fn check_protocol_row((length, expected): (usize, [u8; 32])) {
    let cycle: Vec<u8> = (0..=250).collect();
    let input: Vec<u8> = cycle.iter().copied().cycle().take(length).collect();
    assert_eq!(protocol_result(&input, 0, false), expected);
    assert_eq!(protocol_result(&input, 1024, true), expected);
    assert_eq!(protocol_result(&input, 137, false), expected);
}

/// ´test:integration:ordinary-empty´
#[test]
fn ordinary_empty() {
    assert_eq!(Blake3Algorithm::ID, "io.github.siedelweber.pntransport.blake332");
    assert_eq!(Blake3Algorithm::OUTPUT_LEN, 32);
    check_protocol_row(ROWS[0]);
}

/// ´test:integration:ordinary-one´
#[test]
fn ordinary_one() {
    check_protocol_row(ROWS[1]);
}

/// ´test:integration:ordinary-chunk-edges´
#[test]
fn ordinary_chunk_edges() {
    check_protocol_row(ROWS[2]);
    check_protocol_row(ROWS[3]);
}

fn check_block_edge(length: usize, expected: &str) {
    let cycle: Vec<u8> = (0..=250).collect();
    let input: Vec<u8> = cycle.iter().copied().cycle().take(length).collect();
    for partition in [0, 1024] {
        let mut actual = String::with_capacity(64);
        for byte in protocol_result(&input, partition, false) {
            assert!(write!(&mut actual, "{byte:02x}").is_ok());
        }
        assert_eq!(actual, expected, "input length {length}, partition {partition}");
    }
}

/// ´test:integration:ordinary-block-edges´
#[test]
fn ordinary_block_edges() {
    // The authors' ordinary-mode rows 1024 and 1025 at the source revision named above `ROWS`, first 32 output bytes.
    check_block_edge(1024, "42214739f095a406f3fc83deb889744ac00df831c10daa55189b5d121c855af7");
    check_block_edge(1025, "d00278ae47eb27b34faecf67b4fe263f82d5412916c1ffd97c8cb7fb814b8444");
}

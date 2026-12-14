//! Independently published FNV-1a 64-bit byte vectors for a test-only name algorithm.

use crate::{Expected, Vector};

/// The test-only algorithm's literal byte expectations.
#[must_use]
pub const fn vectors() -> &'static [Vector] {
    &VECTORS
}

// Published FNV-1a 64-bit test vectors in IETF draft-eastlake-fnv.
// Outputs are big-endian bytes of the specified 64-bit words.
static VECTORS: [Vector; 3] = [
    Vector {
        id: "fnv1a64/empty",
        grounds: &["empty input leaves the FNV-1a 64-bit offset basis unchanged"],
        source: "IETF draft-eastlake-fnv FNV-1a 64-bit test vectors",
        identifier: "org.example.test.fnv1a64",
        edition: [0, 0, 0],
        input: b"",
        expected: Expected::Bytes(&[0xcb, 0xf2, 0x9c, 0xe4, 0x84, 0x22, 0x23, 0x25]),
    },
    Vector {
        id: "fnv1a64/a",
        grounds: &["published FNV-1a 64-bit result for the one-byte input a"],
        source: "IETF draft-eastlake-fnv FNV-1a 64-bit test vectors",
        identifier: "org.example.test.fnv1a64",
        edition: [0, 0, 0],
        input: b"a",
        expected: Expected::Bytes(&[0xaf, 0x63, 0xdc, 0x4c, 0x86, 0x01, 0xec, 0x8c]),
    },
    Vector {
        id: "fnv1a64/foobar",
        grounds: &["published FNV-1a 64-bit result for the six-byte input foobar"],
        source: "IETF draft-eastlake-fnv FNV-1a 64-bit test vectors",
        identifier: "org.example.test.fnv1a64",
        edition: [0, 0, 0],
        input: b"foobar",
        expected: Expected::Bytes(&[0x85, 0x94, 0x41, 0x71, 0xf7, 0x39, 0x67, 0xe8]),
    },
];

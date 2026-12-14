//! Static RFC 8949 byte vectors with source-row identities.

use crate::{Expected, Vector};

/// Reviewed RFC rows; unresolved refusals remain in the source JSON only.
#[must_use]
pub const fn vectors() -> &'static [Vector] {
    &VECTORS
}

static VECTORS: [Vector; 110] = [
    // JSON row 0; hex: 00; diagnostic: 0
    Vector {
        id: "rfc8949/row-0",
        grounds: &["0..23 expressed in the same byte as the major type (RFC 8949 §4.2.1 bullet 1)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x00],
        expected: Expected::Bytes(&[0x00]),
    },
    // JSON row 1; hex: 17; diagnostic: 23
    Vector {
        id: "rfc8949/row-1",
        grounds: &[
            "top of the immediate-byte range: 0..23 expressed in the same byte as the major type (RFC 8949 §4.2.1 bullet 1)",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x17],
        expected: Expected::Bytes(&[0x17]),
    },
    // JSON row 2; hex: 1818; diagnostic: 24
    Vector {
        id: "rfc8949/row-2",
        grounds: &[
            "bottom of the uint8-argument range: 24..255 expressed only with an additional uint8_t (RFC 8949 §4.2.1 bullet 1)",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x18, 0x18],
        expected: Expected::Bytes(&[0x18, 0x18]),
    },
    // JSON row 3; hex: 18ff; diagnostic: 255
    Vector {
        id: "rfc8949/row-3",
        grounds: &[
            "top of the uint8-argument range: 24..255 expressed only with an additional uint8_t (RFC 8949 §4.2.1 bullet 1)",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x18, 0xff],
        expected: Expected::Bytes(&[0x18, 0xff]),
    },
    // JSON row 4; hex: 190100; diagnostic: 256
    Vector {
        id: "rfc8949/row-4",
        grounds: &[
            "bottom of the uint16-argument range: 256..65535 expressed only with an additional uint16_t (RFC 8949 §4.2.1 bullet 1)",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x19, 0x01, 0x00],
        expected: Expected::Bytes(&[0x19, 0x01, 0x00]),
    },
    // JSON row 5; hex: 19ffff; diagnostic: 65535
    Vector {
        id: "rfc8949/row-5",
        grounds: &[
            "top of the uint16-argument range: 256..65535 expressed only with an additional uint16_t (RFC 8949 §4.2.1 bullet 1)",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x19, 0xff, 0xff],
        expected: Expected::Bytes(&[0x19, 0xff, 0xff]),
    },
    // JSON row 6; hex: 1a00010000; diagnostic: 65536
    Vector {
        id: "rfc8949/row-6",
        grounds: &[
            "bottom of the uint32-argument range: 65536..4294967295 expressed only with an additional uint32_t (RFC 8949 §4.2.1 bullet 1)",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x1a, 0x00, 0x01, 0x00, 0x00],
        expected: Expected::Bytes(&[0x1a, 0x00, 0x01, 0x00, 0x00]),
    },
    // JSON row 7; hex: 1affffffff; diagnostic: 4294967295
    Vector {
        id: "rfc8949/row-7",
        grounds: &[
            "top of the uint32-argument range: 65536..4294967295 expressed only with an additional uint32_t (RFC 8949 §4.2.1 bullet 1)",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x1a, 0xff, 0xff, 0xff, 0xff],
        expected: Expected::Bytes(&[0x1a, 0xff, 0xff, 0xff, 0xff]),
    },
    // JSON row 8; hex: 1b0000000100000000; diagnostic: 4294967296
    Vector {
        id: "rfc8949/row-8",
        grounds: &[
            "bottom of the uint64-argument range: values from 2^32 up to 2^64-1 require an additional uint64_t, per the general head-width table of RFC 8949 §3 extended by the shortest-form rule of §4.2.1",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x1b, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00],
        expected: Expected::Bytes(&[0x1b, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00]),
    },
    // JSON row 9; hex: 1bffffffffffffffff; diagnostic: 18446744073709551615
    Vector {
        id: "rfc8949/row-9",
        grounds: &["top of major type 0's range (2^64-1), requiring the full uint64_t argument (RFC 8949 §4.2.1 bullet 1)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x1b, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff],
        expected: Expected::Bytes(&[0x1b, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]),
    },
    // JSON row 10; hex: 20; diagnostic: -1
    Vector {
        id: "rfc8949/row-10",
        grounds: &[
            "-1 to -24 expressed in the same byte as the major type (RFC 8949 §4.2.1 bullet 1); value = -1-argument, argument=0",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x20],
        expected: Expected::Bytes(&[0x20]),
    },
    // JSON row 11; hex: 37; diagnostic: -24
    Vector {
        id: "rfc8949/row-11",
        grounds: &[
            "bottom edge of the immediate-byte range for negatives: -1 to -24 expressed in the same byte as the major type (RFC 8949 §4.2.1 bullet 1); value = -1-argument, argument=23",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x37],
        expected: Expected::Bytes(&[0x37]),
    },
    // JSON row 12; hex: 3818; diagnostic: -25
    Vector {
        id: "rfc8949/row-12",
        grounds: &[
            "-25 to -256 expressed only with an additional uint8_t (RFC 8949 §4.2.1 bullet 1); value = -1-argument, argument=24 (0x18)",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x38, 0x18],
        expected: Expected::Bytes(&[0x38, 0x18]),
    },
    // JSON row 13; hex: 38ff; diagnostic: -256
    Vector {
        id: "rfc8949/row-13",
        grounds: &[
            "bottom edge of -25 to -256 range, uint8_t argument (RFC 8949 §4.2.1 bullet 1); value = -1-argument, argument=255 (0xff)",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x38, 0xff],
        expected: Expected::Bytes(&[0x38, 0xff]),
    },
    // JSON row 14; hex: 390100; diagnostic: -257
    Vector {
        id: "rfc8949/row-14",
        grounds: &[
            "-257 to -65536 expressed only with an additional uint16_t (RFC 8949 §4.2.1 bullet 1); value = -1-argument, argument=256 (0x0100)",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x39, 0x01, 0x00],
        expected: Expected::Bytes(&[0x39, 0x01, 0x00]),
    },
    // JSON row 15; hex: 39ffff; diagnostic: -65536
    Vector {
        id: "rfc8949/row-15",
        grounds: &[
            "bottom edge of -257 to -65536 range, uint16_t argument (RFC 8949 §4.2.1 bullet 1); value = -1-argument, argument=65535 (0xffff)",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x39, 0xff, 0xff],
        expected: Expected::Bytes(&[0x39, 0xff, 0xff]),
    },
    // JSON row 16; hex: 3a00010000; diagnostic: -65537
    Vector {
        id: "rfc8949/row-16",
        grounds: &[
            "-65537 to -4294967296 expressed only with an additional uint32_t (RFC 8949 §4.2.1 bullet 1); value = -1-argument, argument=65536 (0x00010000)",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x3a, 0x00, 0x01, 0x00, 0x00],
        expected: Expected::Bytes(&[0x3a, 0x00, 0x01, 0x00, 0x00]),
    },
    // JSON row 17; hex: 3affffffff; diagnostic: -4294967296
    Vector {
        id: "rfc8949/row-17",
        grounds: &[
            "bottom edge of -65537 to -4294967296 range, uint32_t argument (RFC 8949 §4.2.1 bullet 1); value = -1-argument, argument=4294967295 (0xffffffff)",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x3a, 0xff, 0xff, 0xff, 0xff],
        expected: Expected::Bytes(&[0x3a, 0xff, 0xff, 0xff, 0xff]),
    },
    // JSON row 18; hex: 3b0000000100000000; diagnostic: -4294967297
    Vector {
        id: "rfc8949/row-18",
        grounds: &[
            "values requiring the full uint64_t argument on major type 1, per RFC 8949 §3's head-width table extended by §4.2.1's shortest-form rule; value = -1-argument, argument=4294967296",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x3b, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00],
        expected: Expected::Bytes(&[0x3b, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00]),
    },
    // JSON row 19; hex: 3bffffffffffffffff; diagnostic: -18446744073709551616
    Vector {
        id: "rfc8949/row-19",
        grounds: &[
            "bottom of major type 1's range, full uint64_t argument (RFC 8949 §4.2.1 bullet 1); value = -1-argument, argument=18446744073709551615",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x3b, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff],
        expected: Expected::Bytes(&[0x3b, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]),
    },
    // JSON row 20; hex: 40; diagnostic: h''
    Vector {
        id: "rfc8949/row-20",
        grounds: &["empty byte string, length head in immediate byte (RFC 8949 §4.2.1 bullet 1)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x40],
        expected: Expected::Bytes(&[0x40]),
    },
    // JSON row 21; hex: 4401020304; diagnostic: h'01020304'
    Vector {
        id: "rfc8949/row-21",
        grounds: &["byte string of length 4, length head in immediate byte (RFC 8949 §4.2.1 bullet 1)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x44, 0x01, 0x02, 0x03, 0x04],
        expected: Expected::Bytes(&[0x44, 0x01, 0x02, 0x03, 0x04]),
    },
    // JSON row 22; hex: 570000000000000000000000000000000000000000000000; diagnostic: h'00'*23 (byte string, length 23)
    Vector {
        id: "rfc8949/row-22",
        grounds: &[
            "top of the immediate-byte length range for major type 2 (lengths 0..23 in the initial byte, RFC 8949 §4.2.1 bullet 1)",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[
            0x57, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00,
        ],
        expected: Expected::Bytes(&[
            0x57, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00,
        ]),
    },
    // JSON row 23; hex: 5818000000000000000000000000000000000000000000000000; diagnostic: h'00'*24 (byte string, length 24)
    Vector {
        id: "rfc8949/row-23",
        grounds: &[
            "bottom of the uint8-length range for major type 2 (lengths 24..255 need an additional uint8_t, RFC 8949 §4.2.1 bullet 1)",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[
            0x58, 0x18, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ],
        expected: Expected::Bytes(&[
            0x58, 0x18, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ]),
    },
    // JSON row 24; hex: 58ff000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000; diagnostic: h'00'*255 (byte string, length 255)
    Vector {
        id: "rfc8949/row-24",
        grounds: &[
            "top of the uint8-length range for major type 2 (lengths 24..255 need an additional uint8_t, RFC 8949 §4.2.1 bullet 1)",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[
            0x58, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ],
        expected: Expected::Bytes(&[
            0x58, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ]),
    },
    // JSON row 25; hex: 59010000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000; diagnostic: h'00'*256 (byte string, length 256)
    Vector {
        id: "rfc8949/row-25",
        grounds: &[
            "bottom of the uint16-length range for major type 2 (lengths 256..65535 need an additional uint16_t, RFC 8949 §4.2.1 bullet 1)",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[
            0x59, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ],
        expected: Expected::Bytes(&[
            0x59, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ]),
    },
    // JSON row 26; hex: 60; diagnostic: ""
    Vector {
        id: "rfc8949/row-26",
        grounds: &["empty text string, length head in immediate byte (RFC 8949 §4.2.1 bullet 1)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x60],
        expected: Expected::Bytes(&[0x60]),
    },
    // JSON row 27; hex: 6161; diagnostic: "a"
    Vector {
        id: "rfc8949/row-27",
        grounds: &["text string of length 1, length head in immediate byte (RFC 8949 §4.2.1 bullet 1)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x61, 0x61],
        expected: Expected::Bytes(&[0x61, 0x61]),
    },
    // JSON row 28; hex: 6449455446; diagnostic: "IETF"
    Vector {
        id: "rfc8949/row-28",
        grounds: &["text string of length 4, length head in immediate byte (RFC 8949 §4.2.1 bullet 1)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x64, 0x49, 0x45, 0x54, 0x46],
        expected: Expected::Bytes(&[0x64, 0x49, 0x45, 0x54, 0x46]),
    },
    // JSON row 29; hex: 62225c; diagnostic: "\"\\"
    Vector {
        id: "rfc8949/row-29",
        grounds: &[
            "text string containing an escaped quote and backslash character, stored as raw UTF-8 bytes (never escaped in CBOR itself, RFC 8949 §3 major type 3); length head in immediate byte (§4.2.1)",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x62, 0x22, 0x5c],
        expected: Expected::Bytes(&[0x62, 0x22, 0x5c]),
    },
    // JSON row 30; hex: 62c3bc; diagnostic: "\u00fc"
    Vector {
        id: "rfc8949/row-30",
        grounds: &[
            "text string containing U+00FC as its 2-byte UTF-8 encoding; length head in immediate byte (RFC 8949 §4.2.1 bullet 1)",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x62, 0xc3, 0xbc],
        expected: Expected::Bytes(&[0x62, 0xc3, 0xbc]),
    },
    // JSON row 31; hex: 63e6b0b4; diagnostic: "\u6c34"
    Vector {
        id: "rfc8949/row-31",
        grounds: &[
            "text string containing U+6C34 as its 3-byte UTF-8 encoding; length head in immediate byte (RFC 8949 §4.2.1 bullet 1)",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x63, 0xe6, 0xb0, 0xb4],
        expected: Expected::Bytes(&[0x63, 0xe6, 0xb0, 0xb4]),
    },
    // JSON row 32; hex: 64f0908591; diagnostic: "\ud800\udd51"
    Vector {
        id: "rfc8949/row-32",
        grounds: &[
            "text string containing U+10151 (surrogate-pair notation for a supplementary-plane character) as its 4-byte UTF-8 encoding; length head in immediate byte (RFC 8949 §4.2.1 bullet 1)",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x64, 0xf0, 0x90, 0x85, 0x91],
        expected: Expected::Bytes(&[0x64, 0xf0, 0x90, 0x85, 0x91]),
    },
    // JSON row 33; hex: 776161616161616161616161616161616161616161616161; diagnostic: "aaaaaaaaaaaaaaaaaaaaaaa" (text string, length 23)
    Vector {
        id: "rfc8949/row-33",
        grounds: &[
            "top of the immediate-byte length range for major type 3 (lengths 0..23 in the initial byte, RFC 8949 §4.2.1 bullet 1)",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[
            0x77, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61,
            0x61, 0x61, 0x61, 0x61, 0x61,
        ],
        expected: Expected::Bytes(&[
            0x77, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61,
            0x61, 0x61, 0x61, 0x61, 0x61,
        ]),
    },
    // JSON row 34; hex: 7818616161616161616161616161616161616161616161616161; diagnostic: "aaaaaaaaaaaaaaaaaaaaaaaa" (text string, length 24)
    Vector {
        id: "rfc8949/row-34",
        grounds: &[
            "bottom of the uint8-length range for major type 3 (lengths 24..255 need an additional uint8_t, RFC 8949 §4.2.1 bullet 1)",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[
            0x78, 0x18, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61,
            0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61,
        ],
        expected: Expected::Bytes(&[
            0x78, 0x18, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61,
            0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61,
        ]),
    },
    // JSON row 35; hex: 80; diagnostic: []
    Vector {
        id: "rfc8949/row-35",
        grounds: &["empty array, length head in immediate byte (RFC 8949 §4.2.1 bullet 1)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x80],
        expected: Expected::Bytes(&[0x80]),
    },
    // JSON row 36; hex: 83010203; diagnostic: [1, 2, 3]
    Vector {
        id: "rfc8949/row-36",
        grounds: &["array of length 3, length head and all element heads in immediate-byte form (RFC 8949 §4.2.1 bullet 1)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x83, 0x01, 0x02, 0x03],
        expected: Expected::Bytes(&[0x83, 0x01, 0x02, 0x03]),
    },
    // JSON row 37; hex: 8301820203820405; diagnostic: [1, [2, 3], [4, 5]]
    Vector {
        id: "rfc8949/row-37",
        grounds: &["nested arrays, all length and value heads in immediate-byte form (RFC 8949 §4.2.1 bullet 1)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x83, 0x01, 0x82, 0x02, 0x03, 0x82, 0x04, 0x05],
        expected: Expected::Bytes(&[0x83, 0x01, 0x82, 0x02, 0x03, 0x82, 0x04, 0x05]),
    },
    // JSON row 38; hex: 98190102030405060708090a0b0c0d0e0f101112131415161718181819; diagnostic: [1..25]
    Vector {
        id: "rfc8949/row-38",
        grounds: &[
            "array length 25 crosses the immediate/uint8 length boundary (needs additional uint8_t, RFC 8949 §4.2.1 bullet 1), and its own elements 24 and 25 independently cross the immediate/uint8 argument boundary for integers",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[
            0x98, 0x19, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11,
            0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x18, 0x18, 0x19,
        ],
        expected: Expected::Bytes(&[
            0x98, 0x19, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11,
            0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x18, 0x18, 0x19,
        ]),
    },
    // JSON row 39; hex: a0; diagnostic: {}
    Vector {
        id: "rfc8949/row-39",
        grounds: &["empty map, length head in immediate byte (RFC 8949 §4.2.1 bullet 1); vacuously sorted"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xa0],
        expected: Expected::Bytes(&[0xa0]),
    },
    // JSON row 40; hex: a201020304; diagnostic: {1: 2, 3: 4}
    Vector {
        id: "rfc8949/row-40",
        grounds: &["keys 0x01 < 0x03 are correctly sorted bytewise-lexicographically (RFC 8949 §4.2.1 bullet 3)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xa2, 0x01, 0x02, 0x03, 0x04],
        expected: Expected::Bytes(&[0xa2, 0x01, 0x02, 0x03, 0x04]),
    },
    // JSON row 41; hex: a26161016162820203; diagnostic: {"a": 1, "b": [2, 3]}
    Vector {
        id: "rfc8949/row-41",
        grounds: &["keys \"a\" (0x6161) < \"b\" (0x6162) correctly sorted bytewise-lexicographically (RFC 8949 §4.2.1 bullet 3)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xa2, 0x61, 0x61, 0x01, 0x61, 0x62, 0x82, 0x02, 0x03],
        expected: Expected::Bytes(&[0xa2, 0x61, 0x61, 0x01, 0x61, 0x62, 0x82, 0x02, 0x03]),
    },
    // JSON row 42; hex: a56161614161626142616361436164614461656145; diagnostic: {"a": "A", "b": "B", "c": "C", "d": "D", "e": "E"}
    Vector {
        id: "rfc8949/row-42",
        grounds: &[
            "five single-character keys already sorted bytewise-lexicographically by their encoded forms (RFC 8949 §4.2.1 bullet 3)",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[
            0xa5, 0x61, 0x61, 0x61, 0x41, 0x61, 0x62, 0x61, 0x42, 0x61, 0x63, 0x61, 0x43, 0x61, 0x64, 0x61, 0x44, 0x61, 0x65,
            0x61, 0x45,
        ],
        expected: Expected::Bytes(&[
            0xa5, 0x61, 0x61, 0x61, 0x41, 0x61, 0x62, 0x61, 0x42, 0x61, 0x63, 0x61, 0x43, 0x61, 0x64, 0x61, 0x44, 0x61, 0x65,
            0x61, 0x45,
        ]),
    },
    // JSON row 43; hex: a30a01617a02f403; diagnostic: {10: 1, "z": 2, false: 3}
    Vector {
        id: "rfc8949/row-43",
        grounds: &[
            "keys of three different types sorted correctly by bytewise-lexicographic order of their encoded forms: 0x0a < 0x617a < 0xf4, matching the ordering of these exact three key encodings in RFC 8949 §4.2.1's own worked example (items 1, 4, 8)",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xa3, 0x0a, 0x01, 0x61, 0x7a, 0x02, 0xf4, 0x03],
        expected: Expected::Bytes(&[0xa3, 0x0a, 0x01, 0x61, 0x7a, 0x02, 0xf4, 0x03]),
    },
    // JSON row 44; hex: a281186401812002; diagnostic: {[100]: 1, [-1]: 2}
    Vector {
        id: "rfc8949/row-44",
        grounds: &[
            "array keys sorted by bytewise-lexicographic order of their encoded forms: [100] (0x811864) < [-1] (0x8120) because the third byte 0x18 < 0x20, even though 100 > -1 numerically -- matches the order of items 6 and 7 in RFC 8949 §4.2.1's own worked example",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xa2, 0x81, 0x18, 0x64, 0x01, 0x81, 0x20, 0x02],
        expected: Expected::Bytes(&[0xa2, 0x81, 0x18, 0x64, 0x01, 0x81, 0x20, 0x02]),
    },
    // JSON row 45; hex: a2616201616102; diagnostic: {"b": 1, "a": 2}
    Vector {
        id: "rfc8949/row-45",
        grounds: &[
            "map keys not in bytewise-lexicographic order of their encoded forms: \"b\" (0x6162) appears before \"a\" (0x6161), violating the sort requirement",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xa2, 0x61, 0x62, 0x01, 0x61, 0x61, 0x02],
        expected: Expected::Refusal("UnsortedMapKeys"),
    },
    // JSON row 46; hex: a2616101616102; diagnostic: {"a": 1, "a": 2}
    Vector {
        id: "rfc8949/row-46",
        grounds: &[
            "duplicate map key: \"a\" appears twice with byte-identical encoded forms (0x6161); well-formed per RFC 8949 §3 major type 5 (\"A map that has duplicate keys may be well-formed, but it is not valid\") but not canonical, and excluded by the data language's distinctness requirement",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xa2, 0x61, 0x61, 0x01, 0x61, 0x61, 0x02],
        expected: Expected::Refusal("DuplicateMapKey"),
    },
    // JSON row 47; hex: f90000; diagnostic: 0.0
    Vector {
        id: "rfc8949/row-47",
        grounds: &["shortest floating-point encoding that preserves the value (binary16, RFC 8949 §4.2.1)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xf9, 0x00, 0x00],
        expected: Expected::Bytes(&[0xf9, 0x00, 0x00]),
    },
    // JSON row 48; hex: f98000; diagnostic: -0.0
    Vector {
        id: "rfc8949/row-48",
        grounds: &["shortest floating-point encoding that preserves the value (binary16, RFC 8949 §4.2.1)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xf9, 0x80, 0x00],
        expected: Expected::Bytes(&[0xf9, 0x80, 0x00]),
    },
    // JSON row 49; hex: f93c00; diagnostic: 1.0
    Vector {
        id: "rfc8949/row-49",
        grounds: &["shortest floating-point encoding that preserves the value (binary16, RFC 8949 §4.2.1)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xf9, 0x3c, 0x00],
        expected: Expected::Bytes(&[0xf9, 0x3c, 0x00]),
    },
    // JSON row 50; hex: fb3ff199999999999a; diagnostic: 1.1
    Vector {
        id: "rfc8949/row-50",
        grounds: &[
            "1.1 is not exactly representable in binary16 or binary32, so the shortest form that preserves the value is binary64 (RFC 8949 §4.2.1)",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xfb, 0x3f, 0xf1, 0x99, 0x99, 0x99, 0x99, 0x99, 0x9a],
        expected: Expected::Bytes(&[0xfb, 0x3f, 0xf1, 0x99, 0x99, 0x99, 0x99, 0x99, 0x9a]),
    },
    // JSON row 51; hex: f93e00; diagnostic: 1.5
    Vector {
        id: "rfc8949/row-51",
        grounds: &[
            "shortest floating-point encoding that preserves the value (binary16, RFC 8949 §4.2.1); cited by name in the §4.2.1 bullet itself",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xf9, 0x3e, 0x00],
        expected: Expected::Bytes(&[0xf9, 0x3e, 0x00]),
    },
    // JSON row 52; hex: f97bff; diagnostic: 65504.0
    Vector {
        id: "rfc8949/row-52",
        grounds: &["largest finite binary16 value; shortest form that preserves it (RFC 8949 §4.2.1)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xf9, 0x7b, 0xff],
        expected: Expected::Bytes(&[0xf9, 0x7b, 0xff]),
    },
    // JSON row 53; hex: fa47c35000; diagnostic: 100000.0
    Vector {
        id: "rfc8949/row-53",
        grounds: &["exceeds binary16's range, so the shortest form that preserves the value is binary32 (RFC 8949 §4.2.1)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xfa, 0x47, 0xc3, 0x50, 0x00],
        expected: Expected::Bytes(&[0xfa, 0x47, 0xc3, 0x50, 0x00]),
    },
    // JSON row 54; hex: fa7f7fffff; diagnostic: 3.4028234663852886e+38
    Vector {
        id: "rfc8949/row-54",
        grounds: &[
            "largest finite binary32 value, not representable in binary16; shortest form that preserves it (RFC 8949 §4.2.1)",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xfa, 0x7f, 0x7f, 0xff, 0xff],
        expected: Expected::Bytes(&[0xfa, 0x7f, 0x7f, 0xff, 0xff]),
    },
    // JSON row 55; hex: fb7e37e43c8800759c; diagnostic: 1.0e+300
    Vector {
        id: "rfc8949/row-55",
        grounds: &["exceeds binary32's range, so the shortest form that preserves the value is binary64 (RFC 8949 §4.2.1)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xfb, 0x7e, 0x37, 0xe4, 0x3c, 0x88, 0x00, 0x75, 0x9c],
        expected: Expected::Bytes(&[0xfb, 0x7e, 0x37, 0xe4, 0x3c, 0x88, 0x00, 0x75, 0x9c]),
    },
    // JSON row 56; hex: f90001; diagnostic: 5.960464477539063e-8
    Vector {
        id: "rfc8949/row-56",
        grounds: &["smallest positive binary16 subnormal; shortest form that preserves it (RFC 8949 §4.2.1)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xf9, 0x00, 0x01],
        expected: Expected::Bytes(&[0xf9, 0x00, 0x01]),
    },
    // JSON row 57; hex: f90400; diagnostic: 0.00006103515625
    Vector {
        id: "rfc8949/row-57",
        grounds: &["smallest positive normal binary16 value; shortest form that preserves it (RFC 8949 §4.2.1)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xf9, 0x04, 0x00],
        expected: Expected::Bytes(&[0xf9, 0x04, 0x00]),
    },
    // JSON row 58; hex: f9c400; diagnostic: -4.0
    Vector {
        id: "rfc8949/row-58",
        grounds: &["shortest floating-point encoding that preserves the value (binary16, RFC 8949 §4.2.1)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xf9, 0xc4, 0x00],
        expected: Expected::Bytes(&[0xf9, 0xc4, 0x00]),
    },
    // JSON row 59; hex: fbc010666666666666; diagnostic: -4.1
    Vector {
        id: "rfc8949/row-59",
        grounds: &[
            "-4.1 is not exactly representable in binary16 or binary32, so the shortest form that preserves the value is binary64 (RFC 8949 §4.2.1)",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xfb, 0xc0, 0x10, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66],
        expected: Expected::Bytes(&[0xfb, 0xc0, 0x10, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66]),
    },
    // JSON row 60; hex: f97c00; diagnostic: Infinity
    Vector {
        id: "rfc8949/row-60",
        grounds: &["canonical (shortest) encoding of Infinity is binary16 (RFC 8949 §4.2.1)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xf9, 0x7c, 0x00],
        expected: Expected::Bytes(&[0xf9, 0x7c, 0x00]),
    },
    // JSON row 61; hex: f97e00; diagnostic: NaN
    Vector {
        id: "rfc8949/row-61",
        grounds: &[
            "the single preferred NaN encoding for applications with no NaN payload/signaling-NaN needs, per RFC 8949's unnumbered paragraph preceding §4.2 (\"the single NaN encoding 0xf97e00 will suffice\")",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xf9, 0x7e, 0x00],
        expected: Expected::Bytes(&[0xf9, 0x7e, 0x00]),
    },
    // JSON row 62; hex: f9fc00; diagnostic: -Infinity
    Vector {
        id: "rfc8949/row-62",
        grounds: &["canonical (shortest) encoding of -Infinity is binary16 (RFC 8949 §4.2.1)"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xf9, 0xfc, 0x00],
        expected: Expected::Bytes(&[0xf9, 0xfc, 0x00]),
    },
    // JSON row 63; hex: fa7f800000; diagnostic: Infinity (binary32 form)
    Vector {
        id: "rfc8949/row-63",
        grounds: &[
            "not the shortest form: Infinity already round-trips exactly through binary16 (0xf97c00), so encoding it as binary32 violates RFC 8949 §4.2.1's shortest-floating-point-form requirement",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xfa, 0x7f, 0x80, 0x00, 0x00],
        expected: Expected::Refusal("NonShortestFloat"),
    },
    // JSON row 64; hex: fa7fc00000; diagnostic: NaN (binary32 form)
    Vector {
        id: "rfc8949/row-64",
        grounds: &[
            "not the shortest form: this NaN's significand zero-pads down to the preferred binary16 NaN 0xf97e00, so the binary32 encoding violates RFC 8949 §4.2.1's shortest-form requirement",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xfa, 0x7f, 0xc0, 0x00, 0x00],
        expected: Expected::Refusal("NonShortestFloat"),
    },
    // JSON row 65; hex: faff800000; diagnostic: -Infinity (binary32 form)
    Vector {
        id: "rfc8949/row-65",
        grounds: &[
            "not the shortest form: -Infinity already round-trips exactly through binary16 (0xf9fc00), so encoding it as binary32 violates RFC 8949 §4.2.1's shortest-floating-point-form requirement",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xfa, 0xff, 0x80, 0x00, 0x00],
        expected: Expected::Refusal("NonShortestFloat"),
    },
    // JSON row 66; hex: fb7ff0000000000000; diagnostic: Infinity (binary64 form)
    Vector {
        id: "rfc8949/row-66",
        grounds: &[
            "not the shortest form: Infinity already round-trips exactly through binary16 (0xf97c00), so encoding it as binary64 violates RFC 8949 §4.2.1's shortest-floating-point-form requirement",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xfb, 0x7f, 0xf0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        expected: Expected::Refusal("NonShortestFloat"),
    },
    // JSON row 67; hex: fb7ff8000000000000; diagnostic: NaN (binary64 form)
    Vector {
        id: "rfc8949/row-67",
        grounds: &[
            "not the shortest form: this NaN's significand zero-pads down to the preferred binary16 NaN 0xf97e00, so the binary64 encoding violates RFC 8949 §4.2.1's shortest-form requirement",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xfb, 0x7f, 0xf8, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        expected: Expected::Refusal("NonShortestFloat"),
    },
    // JSON row 68; hex: fbfff0000000000000; diagnostic: -Infinity (binary64 form)
    Vector {
        id: "rfc8949/row-68",
        grounds: &[
            "not the shortest form: -Infinity already round-trips exactly through binary16 (0xf9fc00), so encoding it as binary64 violates RFC 8949 §4.2.1's shortest-floating-point-form requirement",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xfb, 0xff, 0xf0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        expected: Expected::Refusal("NonShortestFloat"),
    },
    // JSON row 69; hex: fa3fc00000; diagnostic: 1.5 (binary32 form)
    Vector {
        id: "rfc8949/row-69",
        grounds: &[
            "not the shortest form: 1.5 already round-trips exactly through binary16 (0xf93e00, RFC 8949 Appendix A), so this binary32 encoding (IEEE 754 single-precision bit pattern 0x3fc00000) violates RFC 8949 §4.2.1's shortest-floating-point-form requirement",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xfa, 0x3f, 0xc0, 0x00, 0x00],
        expected: Expected::Refusal("NonShortestFloat"),
    },
    // JSON row 70; hex: f4; diagnostic: false
    Vector {
        id: "rfc8949/row-70",
        grounds: &[
            "simple value in the immediate-byte form (RFC 8949 §4.2.1's shortest-form rule extends to simple values via §3.3's structure); the two-byte form is forbidden outright by §3.3 for any value < 32",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xf4],
        expected: Expected::Bytes(&[0xf4]),
    },
    // JSON row 71; hex: f5; diagnostic: true
    Vector {
        id: "rfc8949/row-71",
        grounds: &["simple value in the immediate-byte form"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xf5],
        expected: Expected::Bytes(&[0xf5]),
    },
    // JSON row 72; hex: f6; diagnostic: null
    Vector {
        id: "rfc8949/row-72",
        grounds: &["simple value in the immediate-byte form"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xf6],
        expected: Expected::Bytes(&[0xf6]),
    },
    // JSON row 73; hex: f7; diagnostic: undefined
    Vector {
        id: "rfc8949/row-73",
        grounds: &[
            "simple value in the immediate-byte form per RFC 8949 §4.2.1/§3.3; note this is a purely RFC-level canonical-encoding judgment -- pn-interchange's restraint invariant separately restricts which simple values an assigned theory may admit at all (only false/true/null without explicit provision), a project-policy question distinct from this byte-level canonicality check",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xf7],
        expected: Expected::Bytes(&[0xf7]),
    },
    // JSON row 74; hex: f0; diagnostic: simple(16)
    Vector {
        id: "rfc8949/row-74",
        grounds: &[
            "unassigned simple value 16, expressible in the immediate byte (values 0..23, RFC 8949 §3.3 Table 4 / §4.2.1)",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xf0],
        expected: Expected::Bytes(&[0xf0]),
    },
    // JSON row 75; hex: f8ff; diagnostic: simple(255)
    Vector {
        id: "rfc8949/row-75",
        grounds: &[
            "simple value 255 exceeds the immediate-byte range (0..23) and correctly uses the two-byte form (additional information 24, argument byte >= 0x20); this is the shortest available form for this value (RFC 8949 §3.3/§4.2.1)",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xf8, 0xff],
        expected: Expected::Bytes(&[0xf8, 0xff]),
    },
    // JSON row 77; hex: 1800; diagnostic: 0 (non-shortest form)
    Vector {
        id: "rfc8949/row-77",
        grounds: &[
            "well-formed CBOR (major type 0, additional info 24, argument byte 0x00) but not canonical: RFC 8949 §4.2.1 requires \"0 to 23 ... MUST be expressed in the same byte as the major type\"",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x18, 0x00],
        expected: Expected::Refusal("NonPreferredHead"),
    },
    // JSON row 78; hex: 1817; diagnostic: 23 (non-shortest form)
    Vector {
        id: "rfc8949/row-78",
        grounds: &[
            "well-formed CBOR (major type 0, additional info 24, argument byte 0x17) but not canonical: 23 sits inside the immediate-byte range and must be expressed as 0x17, not via an additional uint8_t (RFC 8949 §4.2.1 bullet 1)",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x18, 0x17],
        expected: Expected::Refusal("NonPreferredHead"),
    },
    // JSON row 79; hex: 5800; diagnostic: h'' (non-shortest length form)
    Vector {
        id: "rfc8949/row-79",
        grounds: &[
            "well-formed CBOR (major type 2, additional info 24, length byte 0x00) but not canonical: an empty byte string's length must be expressed in the immediate byte (0x40), not via an additional uint8_t (RFC 8949 §4.2.1 bullet 1, \"lengths in major types 2 through 5 ... MUST be as short as possible\")",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x58, 0x00],
        expected: Expected::Refusal("NonPreferredHead"),
    },
    // JSON row 80; hex: d80000; diagnostic: 0(0) -- tag number 0, non-shortest form
    Vector {
        id: "rfc8949/row-80",
        grounds: &[
            "well-formed CBOR (major type 6, additional info 24, tag-number argument byte 0x00, tag content 0x00) but not canonical: tag number 0 fits in the immediate byte (canonical form 0xc0...) so this two-byte tag-number head is non-shortest (RFC 8949 §4.2.1 bullet 1, \"tags MUST be as short as possible\")",
        ],
        source: "derived §4.2.1",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xd8, 0x00, 0x00],
        expected: Expected::Refusal("NonPreferredHead"),
    },
    // JSON row 81; hex: 5f42010243030405ff; diagnostic: (_ h'0102', h'030405')
    Vector {
        id: "rfc8949/row-81",
        grounds: &[
            "indefinite-length byte string: well-formed under RFC 8949 §3.2.3 but forbidden by §4.2.1 (\"Indefinite-length items MUST NOT appear\")",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x5f, 0x42, 0x01, 0x02, 0x43, 0x03, 0x04, 0x05, 0xff],
        expected: Expected::Refusal("IndefiniteLength"),
    },
    // JSON row 82; hex: 7f657374726561646d696e67ff; diagnostic: (_ "strea", "ming")
    Vector {
        id: "rfc8949/row-82",
        grounds: &[
            "indefinite-length text string: well-formed under RFC 8949 §3.2.3 but forbidden by §4.2.1 (\"Indefinite-length items MUST NOT appear\")",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x7f, 0x65, 0x73, 0x74, 0x72, 0x65, 0x61, 0x64, 0x6d, 0x69, 0x6e, 0x67, 0xff],
        expected: Expected::Refusal("IndefiniteLength"),
    },
    // JSON row 83; hex: 9fff; diagnostic: [_ ]
    Vector {
        id: "rfc8949/row-83",
        grounds: &[
            "indefinite-length (empty) array: well-formed under RFC 8949 §3.2.2 but forbidden by §4.2.1 (\"Indefinite-length items MUST NOT appear\")",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x9f, 0xff],
        expected: Expected::Refusal("IndefiniteLength"),
    },
    // JSON row 84; hex: bf6346756ef563416d7421ff; diagnostic: {_ "Fun": true, "Amt": -2}
    Vector {
        id: "rfc8949/row-84",
        grounds: &[
            "indefinite-length map: well-formed under RFC 8949 §3.2.2 but forbidden by §4.2.1 (\"Indefinite-length items MUST NOT appear\")",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xbf, 0x63, 0x46, 0x75, 0x6e, 0xf5, 0x63, 0x41, 0x6d, 0x74, 0x21, 0xff],
        expected: Expected::Refusal("IndefiniteLength"),
    },
    // JSON row 93; hex: 01; diagnostic: 1
    Vector {
        id: "rfc8949/row-93",
        grounds: &["integer encoded with the shortest head that preserves its value"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x01],
        expected: Expected::Bytes(&[0x01]),
    },
    // JSON row 94; hex: 0a; diagnostic: 10
    Vector {
        id: "rfc8949/row-94",
        grounds: &["integer encoded with the shortest head that preserves its value"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x0a],
        expected: Expected::Bytes(&[0x0a]),
    },
    // JSON row 95; hex: 1819; diagnostic: 25
    Vector {
        id: "rfc8949/row-95",
        grounds: &["integer encoded with the shortest head that preserves its value"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x18, 0x19],
        expected: Expected::Bytes(&[0x18, 0x19]),
    },
    // JSON row 96; hex: 1864; diagnostic: 100
    Vector {
        id: "rfc8949/row-96",
        grounds: &["integer encoded with the shortest head that preserves its value"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x18, 0x64],
        expected: Expected::Bytes(&[0x18, 0x64]),
    },
    // JSON row 97; hex: 1903e8; diagnostic: 1000
    Vector {
        id: "rfc8949/row-97",
        grounds: &["integer encoded with the shortest head that preserves its value"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x19, 0x03, 0xe8],
        expected: Expected::Bytes(&[0x19, 0x03, 0xe8]),
    },
    // JSON row 98; hex: 1a000f4240; diagnostic: 1000000
    Vector {
        id: "rfc8949/row-98",
        grounds: &["integer encoded with the shortest head that preserves its value"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x1a, 0x00, 0x0f, 0x42, 0x40],
        expected: Expected::Bytes(&[0x1a, 0x00, 0x0f, 0x42, 0x40]),
    },
    // JSON row 99; hex: 1b000000e8d4a51000; diagnostic: 1000000000000
    Vector {
        id: "rfc8949/row-99",
        grounds: &["integer encoded with the shortest head that preserves its value"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x1b, 0x00, 0x00, 0x00, 0xe8, 0xd4, 0xa5, 0x10, 0x00],
        expected: Expected::Bytes(&[0x1b, 0x00, 0x00, 0x00, 0xe8, 0xd4, 0xa5, 0x10, 0x00]),
    },
    // JSON row 100; hex: c249010000000000000000; diagnostic: 18446744073709551616
    Vector {
        id: "rfc8949/row-100",
        grounds: &[
            "bignum represented as a tag and a definite byte string, with shortest heads; the data language admits tagged values independently of theory restraint",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xc2, 0x49, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        expected: Expected::Bytes(&[0xc2, 0x49, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]),
    },
    // JSON row 101; hex: c349010000000000000000; diagnostic: -18446744073709551617
    Vector {
        id: "rfc8949/row-101",
        grounds: &[
            "bignum represented as a tag and a definite byte string, with shortest heads; the data language admits tagged values independently of theory restraint",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xc3, 0x49, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        expected: Expected::Bytes(&[0xc3, 0x49, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]),
    },
    // JSON row 102; hex: 29; diagnostic: -10
    Vector {
        id: "rfc8949/row-102",
        grounds: &["integer encoded with the shortest head that preserves its value"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x29],
        expected: Expected::Bytes(&[0x29]),
    },
    // JSON row 103; hex: 3863; diagnostic: -100
    Vector {
        id: "rfc8949/row-103",
        grounds: &["integer encoded with the shortest head that preserves its value"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x38, 0x63],
        expected: Expected::Bytes(&[0x38, 0x63]),
    },
    // JSON row 104; hex: 3903e7; diagnostic: -1000
    Vector {
        id: "rfc8949/row-104",
        grounds: &["integer encoded with the shortest head that preserves its value"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x39, 0x03, 0xe7],
        expected: Expected::Bytes(&[0x39, 0x03, 0xe7]),
    },
    // JSON row 105; hex: c074323031332d30332d32315432303a30343a30305a; diagnostic: 0("2013-03-21T20:04:00Z")
    Vector {
        id: "rfc8949/row-105",
        grounds: &[
            "tag and content use shortest heads and the shortest exact numeric representation; theory restraint is separate from data-language admission",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[
            0xc0, 0x74, 0x32, 0x30, 0x31, 0x33, 0x2d, 0x30, 0x33, 0x2d, 0x32, 0x31, 0x54, 0x32, 0x30, 0x3a, 0x30, 0x34, 0x3a,
            0x30, 0x30, 0x5a,
        ],
        expected: Expected::Bytes(&[
            0xc0, 0x74, 0x32, 0x30, 0x31, 0x33, 0x2d, 0x30, 0x33, 0x2d, 0x32, 0x31, 0x54, 0x32, 0x30, 0x3a, 0x30, 0x34, 0x3a,
            0x30, 0x30, 0x5a,
        ]),
    },
    // JSON row 106; hex: c11a514b67b0; diagnostic: 1(1363896240)
    Vector {
        id: "rfc8949/row-106",
        grounds: &[
            "tag and content use shortest heads and the shortest exact numeric representation; theory restraint is separate from data-language admission",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xc1, 0x1a, 0x51, 0x4b, 0x67, 0xb0],
        expected: Expected::Bytes(&[0xc1, 0x1a, 0x51, 0x4b, 0x67, 0xb0]),
    },
    // JSON row 107; hex: c1fb41d452d9ec200000; diagnostic: 1(1363896240.5)
    Vector {
        id: "rfc8949/row-107",
        grounds: &[
            "tag and content use shortest heads and the shortest exact numeric representation; theory restraint is separate from data-language admission",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xc1, 0xfb, 0x41, 0xd4, 0x52, 0xd9, 0xec, 0x20, 0x00, 0x00],
        expected: Expected::Bytes(&[0xc1, 0xfb, 0x41, 0xd4, 0x52, 0xd9, 0xec, 0x20, 0x00, 0x00]),
    },
    // JSON row 108; hex: d74401020304; diagnostic: 23(h'01020304')
    Vector {
        id: "rfc8949/row-108",
        grounds: &[
            "tag and content use shortest heads and the shortest exact numeric representation; theory restraint is separate from data-language admission",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xd7, 0x44, 0x01, 0x02, 0x03, 0x04],
        expected: Expected::Bytes(&[0xd7, 0x44, 0x01, 0x02, 0x03, 0x04]),
    },
    // JSON row 109; hex: d818456449455446; diagnostic: 24(h'6449455446')
    Vector {
        id: "rfc8949/row-109",
        grounds: &[
            "tag and content use shortest heads and the shortest exact numeric representation; theory restraint is separate from data-language admission",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xd8, 0x18, 0x45, 0x64, 0x49, 0x45, 0x54, 0x46],
        expected: Expected::Bytes(&[0xd8, 0x18, 0x45, 0x64, 0x49, 0x45, 0x54, 0x46]),
    },
    // JSON row 110; hex: d82076687474703a2f2f7777772e6578616d706c652e636f6d; diagnostic: 32("http://www.example.com")
    Vector {
        id: "rfc8949/row-110",
        grounds: &[
            "tag and content use shortest heads and the shortest exact numeric representation; theory restraint is separate from data-language admission",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[
            0xd8, 0x20, 0x76, 0x68, 0x74, 0x74, 0x70, 0x3a, 0x2f, 0x2f, 0x77, 0x77, 0x77, 0x2e, 0x65, 0x78, 0x61, 0x6d, 0x70,
            0x6c, 0x65, 0x2e, 0x63, 0x6f, 0x6d,
        ],
        expected: Expected::Bytes(&[
            0xd8, 0x20, 0x76, 0x68, 0x74, 0x74, 0x70, 0x3a, 0x2f, 0x2f, 0x77, 0x77, 0x77, 0x2e, 0x65, 0x78, 0x61, 0x6d, 0x70,
            0x6c, 0x65, 0x2e, 0x63, 0x6f, 0x6d,
        ]),
    },
    // JSON row 111; hex: 826161a161626163; diagnostic: ["a", {"b": "c"}]
    Vector {
        id: "rfc8949/row-111",
        grounds: &["definite array containing text and a one-entry map; shortest heads and vacuous key ordering"],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x82, 0x61, 0x61, 0xa1, 0x61, 0x62, 0x61, 0x63],
        expected: Expected::Bytes(&[0x82, 0x61, 0x61, 0xa1, 0x61, 0x62, 0x61, 0x63]),
    },
    // JSON row 112; hex: 9f018202039f0405ffff; diagnostic: [_ 1, [2, 3], [_ 4, 5]]
    Vector {
        id: "rfc8949/row-112",
        grounds: &[
            "indefinite-length item, including nested forms, is refused where encountered; the data language requires definite lengths and never repairs the supplied bytes",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x9f, 0x01, 0x82, 0x02, 0x03, 0x9f, 0x04, 0x05, 0xff, 0xff],
        expected: Expected::Refusal("IndefiniteLength"),
    },
    // JSON row 113; hex: 9f01820203820405ff; diagnostic: [_ 1, [2, 3], [4, 5]]
    Vector {
        id: "rfc8949/row-113",
        grounds: &[
            "indefinite-length item, including nested forms, is refused where encountered; the data language requires definite lengths and never repairs the supplied bytes",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x9f, 0x01, 0x82, 0x02, 0x03, 0x82, 0x04, 0x05, 0xff],
        expected: Expected::Refusal("IndefiniteLength"),
    },
    // JSON row 114; hex: 83018202039f0405ff; diagnostic: [1, [2, 3], [_ 4, 5]]
    Vector {
        id: "rfc8949/row-114",
        grounds: &[
            "indefinite-length item, including nested forms, is refused where encountered; the data language requires definite lengths and never repairs the supplied bytes",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x83, 0x01, 0x82, 0x02, 0x03, 0x9f, 0x04, 0x05, 0xff],
        expected: Expected::Refusal("IndefiniteLength"),
    },
    // JSON row 115; hex: 83019f0203ff820405; diagnostic: [1, [_ 2, 3], [4, 5]]
    Vector {
        id: "rfc8949/row-115",
        grounds: &[
            "indefinite-length item, including nested forms, is refused where encountered; the data language requires definite lengths and never repairs the supplied bytes",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x83, 0x01, 0x9f, 0x02, 0x03, 0xff, 0x82, 0x04, 0x05],
        expected: Expected::Refusal("IndefiniteLength"),
    },
    // JSON row 116; hex: 9f0102030405060708090a0b0c0d0e0f101112131415161718181819ff; diagnostic: [_ 1, 2, 3, 4, 5, 6, 7, 8, 9,10, 11, 12, 13, 14, 15, 16,17, 18, 19, 20, 21, 22, 23,24, 25]
    Vector {
        id: "rfc8949/row-116",
        grounds: &[
            "indefinite-length item, including nested forms, is refused where encountered; the data language requires definite lengths and never repairs the supplied bytes",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[
            0x9f, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11, 0x12,
            0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x18, 0x18, 0x19, 0xff,
        ],
        expected: Expected::Refusal("IndefiniteLength"),
    },
    // JSON row 117; hex: bf61610161629f0203ffff; diagnostic: {_ "a": 1, "b": [_ 2, 3]}
    Vector {
        id: "rfc8949/row-117",
        grounds: &[
            "indefinite-length item, including nested forms, is refused where encountered; the data language requires definite lengths and never repairs the supplied bytes",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0xbf, 0x61, 0x61, 0x01, 0x61, 0x62, 0x9f, 0x02, 0x03, 0xff, 0xff],
        expected: Expected::Refusal("IndefiniteLength"),
    },
    // JSON row 118; hex: 826161bf61626163ff; diagnostic: ["a", {_ "b": "c"}]
    Vector {
        id: "rfc8949/row-118",
        grounds: &[
            "indefinite-length item, including nested forms, is refused where encountered; the data language requires definite lengths and never repairs the supplied bytes",
        ],
        source: "RFC 8949 Appendix A",
        identifier: "rfc8949",
        edition: [0, 0, 0],
        input: &[0x82, 0x61, 0x61, 0xbf, 0x61, 0x62, 0x61, 0x63, 0xff],
        expected: Expected::Refusal("IndefiniteLength"),
    },
];

#[cfg(test)]
mod tests {
    use super::{Expected, vectors};
    use std::collections::BTreeSet;

    fn canonical_bytes_match(row: &crate::Vector) -> bool {
        matches!(row.expected, Expected::Bytes(bytes) if bytes == row.input)
    }

    /// ´test:unit:source-rows-keep-their-identities-and-outcomes´
    #[test]
    // Justified: every RFC source row has a byte or refusal outcome, never a field outcome.
    #[expect(clippy::unreachable, reason = "RFC rows have byte or refusal outcomes")]
    fn source_rows_keep_their_identities_and_outcomes() {
        let rows = vectors();
        assert_eq!(rows.len(), 110);
        let mut ids = BTreeSet::new();
        let mut canonical = 0;
        let mut refusals = 0;
        for row in rows {
            assert!(ids.insert(row.id));
            assert_eq!(row.identifier, "rfc8949");
            assert_eq!(row.edition, [0, 0, 0]);
            assert_eq!(row.grounds.len(), 1);
            assert_ne!(row.grounds[0], "");
            assert_ne!(row.source, "");
            match row.expected {
                Expected::Bytes(_) => {
                    canonical += 1;
                    assert!(canonical_bytes_match(row), "{}", row.id);
                }
                Expected::Refusal(name) => {
                    refusals += 1;
                    assert_ne!(name, "");
                }
                Expected::Fields(_) => unreachable!("RFC rows have byte or refusal results"),
            }
        }
        assert_eq!((canonical, refusals), (86, 24));
        for index in [76, 85, 86, 87, 88, 89, 90, 91, 92] {
            assert!(!ids.contains(format!("rfc8949/row-{index}").as_str()));
        }
    }

    /// ´test:unit:changed-expected-byte-is-rejected´
    #[test]
    fn changed_expected_byte_is_rejected() {
        let original = &vectors()[0];
        assert!(canonical_bytes_match(original));
        let changed = crate::Vector {
            expected: Expected::Bytes(&[0xff]),
            ..*original
        };
        assert!(!canonical_bytes_match(&changed));
    }
}

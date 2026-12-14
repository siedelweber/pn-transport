//! cbor-serde profiles test controls.

#![cfg(feature = "serde")]

use pn_cbor_serde::serde::de::{self, MapAccess, SeqAccess, Visitor};
use pn_cbor_serde::serde::ser::{SerializeMap, SerializeStruct};
use pn_cbor_serde::serde::{Deserialize, Serialize};
use pn_cbor_serde::{
    CodecProfile, DecodeError, ErrorKind, Frame, Key, Layout, Limits, Member, Mode, NonePolicy, Profile, Ref, Repr,
    encoded_profiled_len, from_profiled_slice, from_slice, to_profiled_slice, to_slice,
};
#[cfg(feature = "alloc")]
use pn_cbor_serde::{from_owned, to_vec};

fn limits() -> Limits {
    Limits {
        bytes: 128,
        items: 32,
        depth: 8,
        scratch: 1024,
        work: 512,
    }
}

#[derive(Debug, PartialEq, Eq)]
struct KeyPair<'a> {
    first: &'a str,
    second: &'a str,
}

impl Serialize for KeyPair<'_> {
    fn serialize<S: pn_cbor_serde::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(2))?;
        map.serialize_entry(self.first, &7u8)?;
        map.serialize_entry(self.second, &8u8)?;
        map.end()
    }
}

impl<'de> Deserialize<'de> for KeyPair<'de> {
    fn deserialize<D: de::Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
        struct PairVisitor;
        impl<'de> Visitor<'de> for PairVisitor {
            type Value = KeyPair<'de>;
            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a two-entry map")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let (first, _): (&'de str, u8) = map.next_entry()?.ok_or_else(|| de::Error::custom("missing first"))?;
                let (second, _): (&'de str, u8) = map.next_entry()?.ok_or_else(|| de::Error::custom("missing second"))?;
                Ok(KeyPair { first, second })
            }
        }
        decoder.deserialize_map(PairVisitor)
    }
}

#[derive(Debug)]
struct EarlyOrder;

impl<'de> Deserialize<'de> for EarlyOrder {
    fn deserialize<D: de::Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
        struct EarlyVisitor;
        impl<'de> Visitor<'de> for EarlyVisitor {
            type Value = EarlyOrder;
            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a declared two-member map")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                while map.next_key::<&str>()?.is_some() {
                    let _: u8 = map.next_value()?;
                }
                Ok(EarlyOrder)
            }
        }
        decoder.deserialize_struct("EarlyOrder", &["b", "a"], EarlyVisitor)
    }
}

/// Each adjacent canonical key comparison spends the current encoded key's
/// length plus one before it can classify order or duplicate membership.
/// ´test:integration:canonical-key-comparison-work´
#[test]
fn canonical_key_comparison_work() {
    let canonical = Profile::new(Mode::Canonical, Repr::Map, NonePolicy::Explicit);
    let cases = [
        ("ordered", "a", "b", None),
        ("duplicate", "a", "a", Some(ErrorKind::DuplicateKey)),
        ("descending", "b", "a", Some(ErrorKind::Canonical)),
        ("common prefix", "aaaaaaaaaaaaaaa", "aaaaaaaaaaaaaab", None),
        (
            "common prefix descending",
            "aaaaaaaaaaaaaab",
            "aaaaaaaaaaaaaaa",
            Some(ErrorKind::Canonical),
        ),
    ];
    for (name, first, second, refusal) in cases {
        // Every fixture key has a one-byte text head. A map head, each scalar
        // value, and each key head cost one item and one emitted/read head;
        // reading a text key also inspects its payload. The comparison adds
        // the second key's encoded length plus one, independently of the
        // bridge's accumulated counter.
        let before_comparison = 2 + (2 + first.len()) + 2 + (2 + second.len());
        let comparison = (1 + second.len()) + 1;
        let required_at_key = before_comparison + comparison;
        let required_complete = required_at_key + if refusal.is_some() { 0 } else { 2 };
        let second_offset = 1 + (1 + first.len()) + 1;
        let value = KeyPair { first, second };
        let mut input = [0u8; 64];
        input[0] = 0xa2;
        let mut cursor = 1;
        for (key, element) in [(first, 7u8), (second, 8u8)] {
            input[cursor] = 0x60 | u8::try_from(key.len()).expect("short text key");
            cursor += 1;
            input[cursor..cursor + key.len()].copy_from_slice(key.as_bytes());
            cursor += key.len();
            input[cursor] = element;
            cursor += 1;
        }
        assert_eq!(
            input[second_offset],
            0x60 | u8::try_from(second.len()).expect("short text key")
        );
        let mut frames = [Frame::empty(); 16];
        let mut allowance = limits();
        allowance.work = required_at_key - 1;
        let error = from_slice::<KeyPair<'_>>(&input[..cursor], &canonical, &mut frames, allowance)
            .expect_err("comparison work must be admitted before order");
        assert_eq!(
            (error.kind(), error.offset()),
            (ErrorKind::Limit, Some(second_offset)),
            "read {name}"
        );
        assert!(error.decode_cause().is_none(), "read {name} must reach comparison");
        let mut output = [0xaau8; 64];
        let error = to_slice(&value, &canonical, &mut output, &mut frames, allowance)
            .expect_err("writer comparison work must be admitted before order");
        assert_eq!((error.kind(), error.offset()), (ErrorKind::Limit, None), "write {name}");
        if refusal.is_none() {
            // The final value must consume the last unit after the comparison.
            allowance.work = required_complete - 1;
            assert_eq!(
                from_slice::<KeyPair<'_>>(&input[..cursor], &canonical, &mut frames, allowance)
                    .expect_err("ordered read needs its complete work")
                    .kind(),
                ErrorKind::Limit,
                "read {name}"
            );
            assert_eq!(
                to_slice(&value, &canonical, &mut output, &mut frames, allowance)
                    .expect_err("ordered writer needs its complete work")
                    .kind(),
                ErrorKind::Limit,
                "write {name}"
            );
        }
        allowance.work = required_complete;
        let read = from_slice::<KeyPair<'_>>(&input[..cursor], &canonical, &mut frames, allowance);
        let written = to_slice(&value, &canonical, &mut output, &mut frames, allowance);
        if let Some(kind) = refusal {
            let error = read.expect_err("read order refusal");
            assert_eq!((error.kind(), error.offset()), (kind, Some(second_offset)), "read {name}");
            let error = written.expect_err("write order refusal");
            assert_eq!((error.kind(), error.offset()), (kind, None), "write {name}");
        } else {
            assert_eq!(read.expect("ordered read"), value, "read {name}");
            let used = written.expect("ordered write");
            assert_eq!(&output[..used], &input[..cursor], "write {name}");
        }
    }
}

/// General semantic equality keeps its existing charge without a canonical debit.
/// ´test:integration:general-key-comparison-work´
#[test]
fn general_key_comparison_work() {
    // General mode re-reads both one-byte text heads and both payloads for
    // semantic equality. It pays those four units, not a canonical debit.
    let general = Profile::new(Mode::General, Repr::Map, NonePolicy::Explicit);
    let value = KeyPair { first: "a", second: "b" };
    let input = [0xa2, 0x61, b'a', 0x07, 0x61, b'b', 0x08];
    let general_work = 2 + (2 + 1) + 2 + (2 + 1) + (2 + 1 + 1) + 2;
    let mut allowance = limits();
    allowance.work = general_work;
    let mut frames = [Frame::empty(); 16];
    assert_eq!(
        from_slice::<KeyPair<'_>>(&input, &general, &mut frames, allowance).expect("general read"),
        value
    );
    let mut output = [0u8; 16];
    let used = to_slice(&value, &general, &mut output, &mut frames, allowance).expect("general write");
    assert_eq!(&output[..used], &input);
    allowance.work = general_work - 1;
    assert_eq!(
        from_slice::<KeyPair<'_>>(&input, &general, &mut frames, allowance)
            .expect_err("general exact work")
            .kind(),
        ErrorKind::Limit
    );
    assert_eq!(
        to_slice(&value, &general, &mut output, &mut frames, allowance)
            .expect_err("general writer exact work")
            .kind(),
        ErrorKind::Limit
    );
}

/// A declared member's early duplicate or descending branch charges before comparison.
/// ´test:integration:declared-early-key-comparison-work´
#[test]
fn declared_early_key_comparison_work() {
    static EARLY_LAYOUT: Layout = Layout::Struct(&[
        Member::new("b", Key::Unsigned(1), child_option_u8),
        Member::new("a", Key::Unsigned(2), child_u8),
    ]);
    let early = Profile::declared(Mode::Canonical, Repr::Map, NonePolicy::Omit, &EARLY_LAYOUT).expect("valid layout");
    let mut frames = [Frame::empty(); 16];
    for (name, input, searches, kind) in [
        (
            "declared duplicate",
            [0xa2, 0x02, 0x09, 0x02, 0x08],
            4,
            ErrorKind::DuplicateKey,
        ),
        ("declared descending", [0xa2, 0x02, 0x09, 0x01, 0x08], 3, ErrorKind::Canonical),
    ] {
        // Two declared names, the map and two key heads, one value, the
        // optional-member gap, and the stated member-search visits precede
        // the early comparison. Its one-byte key costs two more units.
        let before_comparison = 2 + 2 + 2 + searches + 1 + 2 + 2;
        let required = before_comparison + 2;
        let mut allowance = limits();
        allowance.work = required - 1;
        let error = from_slice::<EarlyOrder>(&input, &early, &mut frames, allowance).expect_err("early comparison work");
        assert_eq!((error.kind(), error.offset()), (ErrorKind::Limit, Some(3)), "{name}");
        assert!(error.decode_cause().is_none(), "{name} must reach early comparison");
        allowance.work = required;
        let error = from_slice::<EarlyOrder>(&input, &early, &mut frames, allowance).expect_err("early key order");
        assert_eq!((error.kind(), error.offset()), (kind, Some(3)), "{name}");
    }
}

/// General spelling accepts a wider head while canonical spelling refuses it.
/// ´test:integration:strict-and-general´
#[test]
fn strict_and_general() {
    let canonical = Profile::new(Mode::Canonical, Repr::Array, NonePolicy::Explicit);
    let general = Profile::new(Mode::General, Repr::Array, NonePolicy::Explicit);
    let mut frames = [Frame::empty(); 16];
    assert_eq!(
        from_slice::<u8>(&[0x18, 0x01], &general, &mut frames, limits()).expect("wide one"),
        1
    );
    assert_eq!(
        from_slice::<u8>(&[0x18, 0x01], &canonical, &mut frames, limits())
            .expect_err("nonpreferred")
            .kind(),
        ErrorKind::Canonical
    );
    assert_eq!(
        from_slice::<u8>(&[0x01, 0x02], &general, &mut frames, limits())
            .expect_err("trailing")
            .kind(),
        ErrorKind::Canonical
    );
    assert_eq!(
        from_slice::<u8>(&[0x18], &general, &mut frames, limits())
            .expect_err("truncated")
            .kind(),
        ErrorKind::Canonical
    );
    assert_eq!(
        from_slice::<u8>(&[0xff], &general, &mut frames, limits())
            .expect_err("break")
            .kind(),
        ErrorKind::Canonical
    );
    for error in [
        from_slice::<&str>(&[0x7f, 0x61, b'a', 0xff], &general, &mut frames, limits()).expect_err("chunked text"),
        from_slice::<&[u8]>(&[0x5f, 0x41, b'a', 0xff], &general, &mut frames, limits()).expect_err("chunked bytes"),
    ] {
        assert_eq!(error.kind(), ErrorKind::Unsupported);
        assert_eq!(error.offset(), Some(0));
        assert!(matches!(
            error.decode_cause(),
            Some(DecodeError::IndefiniteLength { offset: 0 })
        ));
    }
}

/// Scalar admission differs by profile while preserving the unsigned boundary.
/// ´test:integration:scalar-boundary´
#[test]
fn scalar_boundary() {
    let canonical = Profile::new(Mode::Canonical, Repr::Array, NonePolicy::Explicit);
    let general = Profile::new(Mode::General, Repr::Array, NonePolicy::Explicit);
    let mut out = [0u8; 32];
    let mut frames = [Frame::empty(); 4];
    let used = to_slice(&u64::MAX, &canonical, &mut out, &mut frames, limits()).expect("unsigned");
    assert_eq!(&out[..used], &[0x1b, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]);
    assert_eq!(
        from_slice::<u64>(&out[..used], &canonical, &mut frames, limits()).expect("read"),
        u64::MAX
    );
    assert_eq!(
        to_slice(&-1i64, &canonical, &mut out, &mut frames, limits())
            .expect_err("signed")
            .kind(),
        ErrorKind::Unsupported
    );
    let used = to_slice(&-1i64, &general, &mut out, &mut frames, limits()).expect("signed general");
    assert_eq!(&out[..used], &[0x20]);
    assert_eq!(
        from_slice::<i64>(&out[..used], &general, &mut frames, limits()).expect("read"),
        -1
    );
    let used = to_slice(&1.0f64, &general, &mut out, &mut frames, limits()).expect("finite float");
    assert_eq!(&out[..used], &[0xf9, 0x3c, 0x00]);
    assert_eq!(
        from_slice::<f64>(&out[..used], &general, &mut frames, limits()).expect("float read"),
        1.0
    );
    assert_eq!(
        to_slice(&1.0f64, &canonical, &mut out, &mut frames, limits())
            .expect_err("canonical float")
            .kind(),
        ErrorKind::Unsupported
    );
    assert_eq!(
        to_slice(&f64::INFINITY, &general, &mut out, &mut frames, limits())
            .expect_err("nonfinite")
            .kind(),
        ErrorKind::Unsupported
    );
    assert_eq!(
        to_slice(&'x', &general, &mut out, &mut frames, limits())
            .expect_err("char")
            .kind(),
        ErrorKind::Unsupported
    );
    for bytes in [&[0xc0, 0x00][..], &[0xe0][..], &[0xf9, 0x3c, 0x00][..]] {
        let error = from_slice::<u8>(bytes, &canonical, &mut frames, limits()).expect_err("unsupported scalar or tag");
        assert_eq!(error.kind(), ErrorKind::Unsupported);
        assert_eq!(error.offset(), Some(0));
        assert!(matches!(
            error.decode_cause(),
            Some(DecodeError::TransportValue { offset: 0 })
        ));
    }
    assert_eq!(
        from_slice::<()>(&[0xf6], &canonical, &mut frames, limits()).expect("null"),
        ()
    );
}

fn child_u8() -> Profile {
    <u8 as CodecProfile>::PROFILE
}
fn child_option_u8() -> Profile {
    <Option<u8> as CodecProfile>::PROFILE
}

#[derive(Debug, PartialEq)]
struct Maybe {
    a: u8,
    b: Option<u8>,
}

impl CodecProfile for Maybe {
    const PROFILE: Profile = match Profile::declared(
        Mode::Canonical,
        Repr::Map,
        NonePolicy::Omit,
        &Layout::Struct(&[
            Member::new("a", Key::Unsigned(1), child_u8),
            Member::new("b", Key::Unsigned(2), child_option_u8),
        ]),
    ) {
        Some(profile) => profile,
        None => panic!("invalid Maybe layout"),
    };
}

impl Serialize for Maybe {
    fn serialize<S: pn_cbor_serde::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut fields = serializer.serialize_struct("Maybe", 2)?;
        fields.serialize_field("a", &self.a)?;
        fields.serialize_field("b", &self.b)?;
        fields.end()
    }
}

impl<'de> Deserialize<'de> for Maybe {
    fn deserialize<D: de::Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
        struct Fields;
        impl<'de> Visitor<'de> for Fields {
            type Value = Maybe;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a declared map")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Maybe, A::Error> {
                let mut a = None;
                let mut b = None;
                while let Some(key) = map.next_key::<&str>()? {
                    match key {
                        "a" => a = Some(map.next_value()?),
                        "b" => b = Some(map.next_value()?),
                        _ => return Err(de::Error::custom("unknown field")),
                    }
                }
                Ok(Maybe {
                    a: a.unwrap_or_default(),
                    b: b.unwrap_or(None),
                })
            }
        }
        decoder.deserialize_struct("Maybe", &["a", "b"], Fields)
    }
}

/// Optional map members change the head count and expose no Option marker.
/// ´test:integration:omit-members´
#[test]
fn omit_members() {
    let mut raw_out = [0xaa; 16];
    let mut raw_frames = [Frame::empty(); 8];
    assert_eq!(
        to_slice(
            &Maybe { a: 7, b: None },
            &Maybe::PROFILE,
            &mut raw_out,
            &mut raw_frames,
            limits()
        )
        .expect_err("omitting declared shape needs a count pass")
        .kind(),
        ErrorKind::Shape
    );
    assert!(raw_out.iter().all(|byte| *byte == 0xaa));
    for (value, expected) in [
        (Maybe { a: 7, b: None }, &[0xa1, 0x01, 0x07][..]),
        (Maybe { a: 7, b: Some(9) }, &[0xa2, 0x01, 0x07, 0x02, 0x09][..]),
    ] {
        let mut out = [0xaa; 32];
        let mut frames = [Frame::empty(); 16];
        let plan = encoded_profiled_len(&value, limits()).expect("plan");
        assert_eq!(plan.output_bytes(), expected.len());
        let written = to_profiled_slice(&value, &mut out, &mut frames, limits()).expect("write");
        assert_eq!(&out[..written], expected);
        assert_eq!(out[written], 0xaa);
        assert_eq!(
            from_profiled_slice::<Maybe>(expected, &mut frames, limits()).expect("read"),
            value
        );
    }
}

/// A declared map accepts a missing option only under omission, in either mode.
/// ´test:integration:declared-map-requires-members´
#[test]
fn declared_map_requires_members() {
    #[derive(Debug, PartialEq)]
    struct Middle {
        b: Option<u8>,
        a: u8,
    }
    impl<'de> Deserialize<'de> for Middle {
        fn deserialize<D: de::Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
            struct Fields;
            impl<'de> Visitor<'de> for Fields {
                type Value = Middle;
                fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    f.write_str("a declared map with an optional first member")
                }
                fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Middle, A::Error> {
                    let mut a = None;
                    let mut b = None;
                    while let Some(key) = map.next_key::<&str>()? {
                        match key {
                            "a" => a = Some(map.next_value()?),
                            "b" => b = Some(map.next_value()?),
                            _ => return Err(de::Error::custom("unknown field")),
                        }
                    }
                    Ok(Middle {
                        b: b.unwrap_or(None),
                        a: a.unwrap_or_default(),
                    })
                }
            }
            decoder.deserialize_struct("Middle", &["b", "a"], Fields)
        }
    }
    static LAYOUT: Layout = Layout::Struct(&[
        Member::new("a", Key::Unsigned(1), child_u8),
        Member::new("b", Key::Unsigned(2), child_option_u8),
    ]);
    static MIDDLE: Layout = Layout::Struct(&[
        Member::new("b", Key::Unsigned(1), child_option_u8),
        Member::new("a", Key::Unsigned(2), child_u8),
    ]);
    let mut frames = [Frame::empty(); 16];
    for mode in [Mode::Canonical, Mode::General] {
        for none in [NonePolicy::Explicit, NonePolicy::Omit] {
            let profile = Profile::declared(mode, Repr::Map, none, &LAYOUT).expect("valid layout");
            if mode == Mode::Canonical && none == NonePolicy::Omit {
                let order_profile = Profile::declared(mode, Repr::Map, none, &MIDDLE).expect("valid layout");
                for (bytes, cause) in [
                    (&[0xa2, 0x02, 0x09, 0x02, 0x08][..], true),
                    (&[0xa2, 0x02, 0x09, 0x01, 0x07][..], false),
                ] {
                    let error = from_slice::<Middle>(bytes, &order_profile, &mut frames, limits()).expect_err("key order");
                    assert!(
                        matches!(
                            (cause, error.decode_cause()),
                            (true, Some(DecodeError::DuplicateMapKey { .. }))
                                | (false, Some(DecodeError::UnsortedMapKeys { .. }))
                        ),
                        "mode={mode:?} none={none:?} cause={cause} error={error:?}"
                    );
                }
            }
            let result = from_slice::<Maybe>(&[0xa1, 0x01, 0x07], &profile, &mut frames, limits());
            if none == NonePolicy::Omit {
                assert_eq!(result.expect("omitted option"), Maybe { a: 7, b: None });
            } else {
                assert_eq!(result.expect_err("missing explicit option").kind(), ErrorKind::Shape);
            }
            let missing_a: &[u8] = if none == NonePolicy::Omit {
                &[0xa1, 0x02, 0x07]
            } else {
                &[0xa1, 0x02, 0x81, 0x00]
            };
            assert_eq!(
                from_slice::<Maybe>(missing_a, &profile, &mut frames, limits())
                    .expect_err("missing required member")
                    .kind(),
                ErrorKind::Shape
            );
            let middle = Profile::declared(mode, Repr::Map, none, &MIDDLE).expect("valid middle layout");
            let result = from_slice::<Middle>(&[0xa1, 0x02, 0x07], &middle, &mut frames, limits());
            if none == NonePolicy::Omit {
                assert_eq!(result.expect("skipped option"), Middle { a: 7, b: None });
            } else {
                assert_eq!(result.expect_err("missing explicit middle").kind(), ErrorKind::Shape);
            }
            let missing_required: &[u8] = if none == NonePolicy::Omit {
                &[0xa1, 0x01, 0x09]
            } else {
                &[0xa1, 0x01, 0x82, 0x01, 0x09]
            };
            assert_eq!(
                from_slice::<Middle>(missing_required, &middle, &mut frames, limits())
                    .expect_err("missing trailing required member")
                    .kind(),
                ErrorKind::Shape
            );
        }
    }
}

/// Invalid runtime declarations refuse without panicking.
/// ´test:integration:runtime-layout-refuses-without-panicking´
#[test]
fn runtime_layout_refuses_without_panicking() {
    static DUPLICATE: Layout = Layout::Struct(&[
        Member::new("a", Key::Unsigned(1), child_u8),
        Member::new("a", Key::Unsigned(2), child_u8),
    ]);
    assert!(Profile::declared(Mode::Canonical, Repr::Map, NonePolicy::Explicit, &DUPLICATE).is_none());
    assert!(
        Profile::new(Mode::Canonical, Repr::Map, NonePolicy::Explicit)
            .with_layout(&DUPLICATE)
            .is_none()
    );
}

/// A box uses the contained struct's map and array declarations directly.
/// ´test:integration:boxed-declared-struct´
#[test]
fn boxed_declared_struct() {
    let mut out = [0xaa; 32];
    let mut frames = [Frame::empty(); 16];
    let map = Box::new(Maybe { a: 7, b: None });
    let written = to_profiled_slice(&map, &mut out, &mut frames, limits()).expect("boxed map");
    assert_eq!(&out[..written], &[0xa1, 0x01, 0x07]);
    assert_eq!(
        from_profiled_slice::<Box<Maybe>>(&out[..written], &mut frames, limits()).expect("boxed map read"),
        map
    );
    let array = Box::new(MaybeArray(7, None));
    let written = to_profiled_slice(&array, &mut out, &mut frames, limits()).expect("boxed array");
    assert_eq!(&out[..written], &[0x81, 0x07]);
    assert_eq!(
        from_profiled_slice::<Box<MaybeArray>>(&out[..written], &mut frames, limits()).expect("boxed array read"),
        array
    );
}

#[derive(Debug, PartialEq)]
struct MaybeArray(u8, Option<u8>);

impl CodecProfile for MaybeArray {
    const PROFILE: Profile = match Profile::declared(
        Mode::Canonical,
        Repr::Array,
        NonePolicy::Omit,
        &Layout::Struct(&[
            Member::new("a", Key::Unsigned(1), child_u8),
            Member::new("b", Key::Unsigned(2), child_option_u8),
        ]),
    ) {
        Some(profile) => profile,
        None => panic!("invalid MaybeArray layout"),
    };
}

impl Serialize for MaybeArray {
    fn serialize<S: pn_cbor_serde::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut fields = serializer.serialize_struct("MaybeArray", 2)?;
        fields.serialize_field("a", &self.0)?;
        fields.serialize_field("b", &self.1)?;
        fields.end()
    }
}

impl<'de> Deserialize<'de> for MaybeArray {
    fn deserialize<D: de::Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
        struct Fields;
        impl<'de> Visitor<'de> for Fields {
            type Value = MaybeArray;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a declared array")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<MaybeArray, A::Error> {
                let a = seq.next_element()?.ok_or_else(|| de::Error::custom("missing a"))?;
                let b = seq.next_element()?.ok_or_else(|| de::Error::custom("missing b"))?;
                Ok(MaybeArray(a, b))
            }
        }
        decoder.deserialize_struct("MaybeArray", &["a", "b"], Fields)
    }
}

/// A trailing absent array member shortens the head while the typed visitor sees None.
/// ´test:integration:trailing-array-omission´
#[test]
fn trailing_array_omission() {
    for (value, expected) in [
        (MaybeArray(7, None), &[0x81, 0x07][..]),
        (MaybeArray(7, Some(9)), &[0x82, 0x07, 0x09][..]),
    ] {
        let mut out = [0xaa; 16];
        let mut frames = [Frame::empty(); 8];
        let written = to_profiled_slice(&value, &mut out, &mut frames, limits()).expect("write");
        assert_eq!(&out[..written], expected);
        assert_eq!(
            from_profiled_slice::<MaybeArray>(expected, &mut frames, limits()).expect("read"),
            value
        );
    }
}

struct GeneralChild(u8);
impl CodecProfile for GeneralChild {
    const PROFILE: Profile = match Profile::declared(Mode::General, Repr::Array, NonePolicy::Explicit, &Layout::Newtype(child_u8))
    {
        Some(profile) => profile,
        None => panic!("invalid GeneralChild layout"),
    };
}
impl Serialize for GeneralChild {
    fn serialize<S: pn_cbor_serde::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_newtype_struct("GeneralChild", &self.0)
    }
}

impl<'de> Deserialize<'de> for GeneralChild {
    fn deserialize<D: de::Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
        struct Newtype;

        impl<'de> de::Visitor<'de> for Newtype {
            type Value = GeneralChild;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a GeneralChild newtype")
            }

            fn visit_newtype_struct<D: de::Deserializer<'de>>(self, decoder: D) -> Result<Self::Value, D::Error> {
                u8::deserialize(decoder).map(GeneralChild)
            }
        }

        decoder.deserialize_newtype_struct("GeneralChild", Newtype)
    }
}

/// A hand-written reader cannot request a scalar while its profile declares a newtype.
/// ´test:integration:mislabelled-newtype-reader-refuses´
#[test]
fn mislabelled_newtype_reader_refuses() {
    #[derive(Debug)]
    struct Mislabeled;

    impl CodecProfile for Mislabeled {
        const PROFILE: Profile = GeneralChild::PROFILE;
    }

    impl<'de> Deserialize<'de> for Mislabeled {
        fn deserialize<D: de::Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
            u8::deserialize(decoder).map(|_| Self)
        }
    }

    let mut frames = [Frame::empty(); 4];
    assert_eq!(
        from_profiled_slice::<Mislabeled>(&[0x09], &mut frames, limits())
            .expect_err("scalar event under newtype layout")
            .kind(),
        ErrorKind::Shape
    );
}

/// A canonical parent cannot be weakened by a declared general child.
/// ´test:integration:recursive-profile-conflict´
#[test]
fn recursive_profile_conflict() {
    let value = (1u8, GeneralChild(2));
    let mut out = [0xaa; 32];
    let mut frames = [Frame::empty(); 16];
    assert_eq!(
        to_profiled_slice(&value, &mut out, &mut frames, limits())
            .expect_err("conflict")
            .kind(),
        ErrorKind::ProfileConflict
    );
    assert!(out.iter().all(|byte| *byte == 0xaa));
    assert_eq!(
        from_profiled_slice::<(u8, GeneralChild)>(&[0x82, 0x01, 0x02], &mut frames, limits())
            .err()
            .expect("read conflict")
            .kind(),
        ErrorKind::ProfileConflict
    );
}

/// A pure mixed traversal's plan matches its emitted bytes and frame bound.
/// ´test:integration:length-plan-matches-success´
#[test]
fn length_plan_matches_success() {
    let value = (3u8, Some(5u8));
    let plan = encoded_profiled_len(&value, limits()).expect("plan");
    let mut out = [0xaa; 32];
    let mut frames = [Frame::empty(); 16];
    let written = to_profiled_slice(&value, &mut out, &mut frames, limits()).expect("write");
    assert_eq!(written, plan.output_bytes());
    assert_eq!(&out[..written], &[0x82, 0x03, 0x82, 0x01, 0x05]);
    assert!(plan.frame_slots() <= frames.len());
    let mixed = (Maybe { a: 7, b: None }, Ref::from_word([0x5a; 32]));
    let mixed_plan = encoded_profiled_len(&mixed, limits()).expect("mixed plan");
    let mut mixed_out = [0xaa; 64];
    let mixed_written = to_profiled_slice(&mixed, &mut mixed_out, &mut frames, limits()).expect("mixed write");
    assert_eq!(mixed_plan.output_bytes(), 38);
    assert_eq!(mixed_written, mixed_plan.output_bytes());
    assert_eq!(&mixed_out[..5], &[0x82, 0xa1, 0x01, 0x07, 0x58]);
    assert_eq!(mixed_out[5], 0x20);
    assert_eq!(&mixed_out[6..38], &[0x5a; 32]);
    assert!(mixed_plan.frame_slots() <= frames.len());
    #[cfg(feature = "alloc")]
    {
        let raw = Profile::new(Mode::Canonical, Repr::Array, NonePolicy::Explicit);
        assert_eq!(to_vec(&value, &raw, limits()).expect("owned write"), out[..written]);
        assert_eq!(
            from_owned::<(u8, Option<u8>)>(&out[..written], &raw, limits()).expect("owned read"),
            value
        );
    }
}

struct ChangingOption(std::cell::Cell<bool>);

impl CodecProfile for ChangingOption {
    const PROFILE: Profile = match Profile::declared(
        Mode::Canonical,
        Repr::Map,
        NonePolicy::Omit,
        &Layout::Struct(&[Member::new("b", Key::Unsigned(1), child_option_u8)]),
    ) {
        Some(profile) => profile,
        None => panic!("invalid changing option layout"),
    };
}

impl Serialize for ChangingOption {
    fn serialize<S: pn_cbor_serde::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut fields = serializer.serialize_struct("ChangingOption", 1)?;
        if self.0.replace(true) {
            fields.serialize_field("b", &Option::<u8>::None)?;
        } else {
            fields.serialize_field("b", &Some(9u8))?;
        }
        fields.end()
    }
}

/// A changed omission count refuses and clears the written prefix.
/// ´test:integration:changed-omission-clears-prefix´
#[test]
fn changed_omission_clears_prefix() {
    let mut out = [0xaa; 16];
    let mut frames = [Frame::empty(); 8];
    let error = to_profiled_slice(&ChangingOption(std::cell::Cell::new(false)), &mut out, &mut frames, limits())
        .expect_err("changed omission");
    assert_eq!(error.kind(), ErrorKind::Shape);
    assert_eq!(out[0], 0);
    assert!(out[1..].iter().all(|byte| *byte == 0xaa));
}

// Justified: Fixed profile test failure in panicking_child.
#[expect(clippy::panic, reason = "fixed profile test failure")]
fn panicking_child() -> Profile {
    panic!("child profile")
}

struct PanickingChild;

impl CodecProfile for PanickingChild {
    const PROFILE: Profile = match Profile::declared(
        Mode::Canonical,
        Repr::Map,
        NonePolicy::Explicit,
        &Layout::Struct(&[Member::new("x", Key::Unsigned(1), panicking_child)]),
    ) {
        Some(profile) => profile,
        None => panic!("invalid panic witness layout"),
    };
}

impl Serialize for PanickingChild {
    fn serialize<S: pn_cbor_serde::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut fields = serializer.serialize_struct("PanickingChild", 1)?;
        fields.serialize_field("x", &7u8)?;
        fields.end()
    }
}

/// A child accessor panic cannot publish a partial output.
/// ´test:integration:child-accessor-unwind-publishes-nothing´
#[test]
fn child_accessor_unwind_publishes_nothing() {
    let mut out = [0xaa; 16];
    let mut frames = [Frame::empty(); 8];
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = to_slice(&PanickingChild, &PanickingChild::PROFILE, &mut out, &mut frames, limits());
    }));
    assert!(result.is_err());
    assert_eq!(&out[..2], &[0, 0]);
    assert!(out[2..].iter().all(|byte| *byte == 0xaa));
}

struct OptionalOnce(std::cell::Cell<usize>);

impl CodecProfile for OptionalOnce {
    const PROFILE: Profile =
        match Profile::declared(Mode::Canonical, Repr::Array, NonePolicy::Explicit, &Layout::Option(child_u8)) {
            Some(profile) => profile,
            None => panic!("invalid optional witness layout"),
        };
}

impl Serialize for OptionalOnce {
    fn serialize<S: pn_cbor_serde::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.set(self.0.get() + 1);
        serializer.serialize_some(&9u8)
    }
}

fn child_optional_once() -> Profile {
    OptionalOnce::PROFILE
}

struct OnceStruct(OptionalOnce);

impl CodecProfile for OnceStruct {
    const PROFILE: Profile = match Profile::declared(
        Mode::Canonical,
        Repr::Map,
        NonePolicy::Omit,
        &Layout::Struct(&[Member::new("b", Key::Unsigned(1), child_optional_once)]),
    ) {
        Some(profile) => profile,
        None => panic!("invalid once witness layout"),
    };
}

impl Serialize for OnceStruct {
    fn serialize<S: pn_cbor_serde::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut fields = serializer.serialize_struct("OnceStruct", 1)?;
        fields.serialize_field("b", &self.0)?;
        fields.end()
    }
}

/// Each optional member is visited once per pass.
/// ´test:integration:optional-member-has-one-event-per-pass´
#[test]
fn optional_member_has_one_event_per_pass() {
    let value = OnceStruct(OptionalOnce(std::cell::Cell::new(0)));
    let mut out = [0xaa; 16];
    let mut frames = [Frame::empty(); 8];
    let written = to_profiled_slice(&value, &mut out, &mut frames, limits()).expect("write");
    assert_eq!(&out[..written], &[0xa1, 0x01, 0x09]);
    assert_eq!(value.0.0.get(), 2);
}

struct ChangingCount(std::cell::Cell<bool>);

impl Serialize for ChangingCount {
    fn serialize<S: pn_cbor_serde::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.0.replace(true) {
            [1u8, 2].serialize(serializer)
        } else {
            [1u8].serialize(serializer)
        }
    }
}

impl CodecProfile for ChangingCount {
    const PROFILE: Profile = Profile::new(Mode::Canonical, Repr::Array, NonePolicy::Explicit);
}

/// A changed traversal count cannot publish a prefix from the first pass.
/// ´test:integration:changed-count-clears-prefix´
#[test]
fn changed_count_clears_prefix() {
    let value = ChangingCount(std::cell::Cell::new(false));
    let mut out = [0xaa; 16];
    let mut frames = [Frame::empty(); 8];
    let error = to_profiled_slice(&value, &mut out, &mut frames, limits()).expect_err("changed count");
    assert_eq!(error.kind(), ErrorKind::Shape);
    assert!(out[..3].iter().all(|byte| *byte == 0));
    assert!(out[3..].iter().all(|byte| *byte == 0xaa));
}

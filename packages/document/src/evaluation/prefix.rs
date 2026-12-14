//! Built-in descriptor prefix grammars over the complete borrowed field.

#![deny(clippy::indexing_slicing, clippy::arithmetic_side_effects)]

use core::cmp::Ordering;

use pn_cbor_serde::account::{Count, CountInputFailure, HostResourceFailure, Lane, Stop};
use pn_cbor_serde::extents::check_prefix;

/// A completed built-in grammar spelling.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct DecodedPrefix {
    pub(super) magnitude: Count,
    pub(super) consumed: usize,
}

/// A descriptor-level prefix refusal before an extent is considered.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum PrefixFailure {
    Malformed,
    OperandFailure,
    HostResourceFailure(HostResourceFailure),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Justified: The selected-root evaluator chooses both built-in grammars under def:constraints:descriptor-prefix-reading.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "def:constraints:descriptor-prefix-reading selects both grammar variants"
    )
)]
pub(super) enum PrefixGrammar {
    UintBeMin,
    U8TaggedLeMin,
}

/// Decode one complete field without treating a surplus suffix as a second field.
// Justified: The descriptor evaluator will call this decoder under alg:constraints:guide-package-requests.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "alg:constraints:guide-package-requests joins prefix decoding to descriptor evaluation"
    )
)]
pub(super) fn decode(field: &[u8], grammar: PrefixGrammar) -> Result<DecodedPrefix, PrefixFailure> {
    match grammar {
        PrefixGrammar::UintBeMin => decode_be(field),
        PrefixGrammar::U8TaggedLeMin => decode_tagged_le(field),
    }
}

fn decode_be(field: &[u8]) -> Result<DecodedPrefix, PrefixFailure> {
    let Some(&first) = field.first() else {
        return Err(PrefixFailure::Malformed);
    };
    if first == 0 && field.len() != 1 {
        return Err(PrefixFailure::OperandFailure);
    }
    let magnitude = Count::from_be_bytes(field).map_err(|failure| match failure {
        CountInputFailure::Empty => PrefixFailure::Malformed,
        CountInputFailure::Nonminimal => PrefixFailure::OperandFailure,
        CountInputFailure::HostResourceFailure(cause) => PrefixFailure::HostResourceFailure(cause),
    })?;
    Ok(DecodedPrefix {
        magnitude,
        consumed: field.len(),
    })
}

fn decode_tagged_le(field: &[u8]) -> Result<DecodedPrefix, PrefixFailure> {
    let Some(&tag) = field.first() else {
        return Err(PrefixFailure::Malformed);
    };
    // The leading octet selects the complete one-, three-, five- or nine-octet
    // spelling and the least magnitude that spelling may carry.
    let (required, minimum) = match tag {
        0..=252 => (1, 0),
        253 => (3, 253),
        254 => (5, 65_536),
        _ => (9, 4_294_967_296),
    };
    if field.len() < required {
        return Err(PrefixFailure::Malformed);
    }
    if field.len() > required {
        return Err(PrefixFailure::OperandFailure);
    }
    if required == 1 {
        return Ok(DecodedPrefix {
            magnitude: Count::from_u64(u64::from(tag)),
            consumed: 1,
        });
    }
    // The grammar caps this payload at eight octets, so the stack buffer is exact.
    let mut little_endian = [0u8; 8];
    for (destination, source) in little_endian.iter_mut().zip(field.iter().skip(1)) {
        *destination = *source;
    }
    let magnitude = Count::from_u64(u64::from_le_bytes(little_endian));
    if magnitude.cmp_exact(&Count::from_u64(minimum)) == Ordering::Less {
        return Err(PrefixFailure::OperandFailure);
    }
    Ok(DecodedPrefix {
        magnitude,
        consumed: required,
    })
}

/// A claim's three-way extent result, or the account's original stop.
#[derive(Debug)]
pub(super) enum ExtentResult<'account> {
    Holds,
    Fails,
    // Justified: The selected-root evaluator carries this stop under tab:constraints:descriptor-outcomes.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "tab:constraints:descriptor-outcomes retains the original stop")
    )]
    Stopped(Stop<'account>),
}

/// Map the codec's two-way backed check to the descriptor's three-way result.
/// The codec admits the one prescribed natural comparison; the second read of
/// its result below has no second logical comparison admission.
// Justified: The selected-root measurement join will call this check under arg:constraints:guide-extent-diagnosis.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "arg:constraints:guide-extent-diagnosis consumes this result after selected-root measurement"
    )
)]
pub(super) fn check_claim<'account>(claim: &Count, actual: &Count, lane: &Lane<'account>) -> ExtentResult<'account> {
    if let Err(stop) = check_prefix(claim, actual, lane) {
        return ExtentResult::Stopped(stop);
    }
    if claim.cmp_exact(actual) == Ordering::Less {
        ExtentResult::Fails
    } else {
        ExtentResult::Holds
    }
}

#[cfg(test)]
mod tests {
    use super::{ExtentResult, PrefixFailure, PrefixGrammar, check_claim, decode};
    use pn_cbor_serde::account::{Allowance, Count, FailureClass, LaneAccount, begin};

    /// ´test:unit:tagged-transitions´
    #[test]
    fn tagged_transitions() {
        let cases: &[(&[u8], u64)] = &[
            (&[0xfc], 252),
            (&[0xfd, 0xfd, 0x00], 253),
            (&[0xfd, 0xff, 0xff], 65_535),
            (&[0xfe, 0x00, 0x00, 0x01, 0x00], 65_536),
            (&[0xfe, 0xff, 0xff, 0xff, 0xff], 4_294_967_295),
            (&[0xff, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00], 4_294_967_296),
        ];
        for &(bytes, expected) in cases {
            let actual = decode(bytes, PrefixGrammar::U8TaggedLeMin);
            assert_eq!(actual.ok().map(|value| value.magnitude), Some(Count::from_u64(expected)));
        }
    }

    /// ´test:unit:malformed-and-nonminimal´
    #[test]
    fn malformed_and_nonminimal() {
        for bytes in [
            &[0xfd, 0xfc, 0x00][..],
            &[0xfe, 0xff, 0xff, 0x00, 0x00],
            &[0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00],
            &[0x01, 0x00],
        ] {
            assert_eq!(
                decode(bytes, PrefixGrammar::U8TaggedLeMin).err(),
                Some(PrefixFailure::OperandFailure)
            );
        }
        for bytes in [&[0xfd][..], &[0xfe, 0x00, 0x00]] {
            assert_eq!(
                decode(bytes, PrefixGrammar::U8TaggedLeMin).err(),
                Some(PrefixFailure::Malformed)
            );
        }
        assert_eq!(decode(&[], PrefixGrammar::UintBeMin).err(), Some(PrefixFailure::Malformed));
        assert_eq!(
            decode(&[0x00, 0x01], PrefixGrammar::UintBeMin).err(),
            Some(PrefixFailure::OperandFailure)
        );
        assert_eq!(
            decode(&[0x00], PrefixGrammar::UintBeMin).ok().map(|value| value.magnitude),
            Some(Count::zero())
        );
    }

    /// ´test:unit:prefix-extent-three-way´
    #[test]
    fn prefix_extent_three_way() -> Result<(), &'static str> {
        for (claim, actual, expected) in [(2, 3, 0), (3, 3, 1), (4, 3, 2)] {
            let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
            let lane = owner.root().ok_or("root")?;
            let result = check_claim(&Count::from_u64(claim), &Count::from_u64(actual), &lane);
            match (result, expected) {
                (ExtentResult::Fails, 0) | (ExtentResult::Holds, 1) => {
                    assert_eq!(
                        lane.snapshot().map_err(|_| "snapshot")?.spent_or_peak.work,
                        Count::from_u64(1_543)
                    );
                }
                (ExtentResult::Stopped(stop), 2) => {
                    assert_eq!(stop.class(), FailureClass::Malformed);
                    assert_eq!(
                        lane.snapshot().map_err(|_| "snapshot")?.spent_or_peak.work,
                        Count::from_u64(1_030)
                    );
                }
                _ => return Err("wrong extent classification"),
            }
        }
        Ok(())
    }
}

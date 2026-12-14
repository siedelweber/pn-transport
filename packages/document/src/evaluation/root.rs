//! Selected-root registry and the shared, ordered admission lookup.

use std::fmt;

use pn_cbor_serde::account::{Count, HostResourceFailure, Lane, OperationFailure, PrimitiveCost, Stop};

/// Admitted operation suppliers for selected-root preparation.
///
/// The empty form is usable before extension discovery supplies entries.
pub struct AdmittedRegistry {
    entries: Vec<AdmittedEntry>,
}

impl fmt::Debug for AdmittedRegistry {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AdmittedRegistry")
            .field("entry_count", &self.entries.len())
            .finish()
    }
}

// The predicate and operation adapter changes supply the variants. No `Debug` is derived: the
// registry writes only its entry count, and the predicate entry these variants carry has none.
// Justified: the specified registry enum is uninhabited until its adapter changes supply variants.
#[expect(
    clippy::empty_enums,
    reason = "sig:adapters:predicate-guide-entry supplies the Predicate, PrefixGrammar and Membership variants"
)]
pub(crate) enum AdmittedEntry {}

// Justified: selected-root preparation has not yet supplied the entry consumers.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "sig:adapters:predicate-guide-entry supplies the entry consumers")
)]
impl AdmittedEntry {
    // Justified: no reference to an entry can be constructed while this enum has no variants.
    #[expect(
        clippy::uninhabited_references,
        reason = "no entry exists until sig:adapters:predicate-guide-entry supplies the variant this key reads"
    )]
    fn key(&self) -> (RegistryRole, &str, u64) {
        match *self {}
    }

    // Justified: no reference to an entry can be constructed while this enum has no variants.
    #[expect(
        clippy::uninhabited_references,
        reason = "no entry exists until sig:adapters:predicate-guide-entry supplies the variant whose evidence this reads"
    )]
    fn evidence_available(&self) -> bool {
        match *self {}
    }
}

/// The role whose ordered candidate sequence is searched.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RegistryRole {
    // Justified: selected-root preparation has not yet supplied the predicate consumer.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "sig:cbor:selected-root-guide-root supplies the predicate consumer")
    )]
    Predicate,
    // Justified: extension discovery has not yet supplied the grammar consumer.
    #[expect(dead_code, reason = "dec:adapters:registry-boundary supplies the grammar consumer")]
    PrefixGrammar,
    // Justified: extension discovery has not yet supplied the membership consumer.
    #[expect(dead_code, reason = "dec:adapters:registry-boundary supplies the membership consumer")]
    Membership,
    // Justified: extension discovery has not yet supplied the source consumer.
    #[expect(dead_code, reason = "dec:adapters:registry-boundary supplies the source consumer")]
    Source,
    // Justified: extension discovery has not yet supplied the observation sink consumer.
    #[expect(dead_code, reason = "dec:adapters:registry-boundary supplies the observation sink consumer")]
    ObservationSink,
}

/// Exact identity supplied by a registry consumer.
#[derive(Debug)]
pub(crate) struct RegistryQuery<'query> {
    pub role: RegistryRole,
    pub identifier: &'query str,
    pub semantic_edition: u64,
}

/// Result of a role-specific admitted-entry search.
pub(crate) enum RegistryResolution<'registry> {
    // Justified: selected-root preparation has not yet supplied the lookup consumer.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "sig:cbor:selected-root-guide-root supplies the lookup consumer")
    )]
    Unknown,
    EvidenceUnavailable,
    // Justified: extension discovery has not yet supplied admitted entries.
    #[expect(dead_code, reason = "dec:adapters:registry-boundary supplies admitted entries")]
    Admitted(&'registry AdmittedEntry),
}

impl AdmittedRegistry {
    /// Create the valid registry with no admitted entries or reservations.
    #[must_use]
    pub fn empty() -> Self {
        Self { entries: Vec::new() }
    }

    /// Search the selected role in canonical entry order with the default logical trace.
    ///
    /// # Errors
    /// Returns the account's original stop if any prescribed primitive is refused.
    // Justified: selected-root preparation has not yet supplied the lookup caller.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "sig:cbor:selected-root-guide-root supplies the lookup caller")
    )]
    pub(crate) fn resolve<'registry, 'account>(
        &'registry self,
        query: &RegistryQuery<'_>,
        lane: &Lane<'account>,
    ) -> Result<RegistryResolution<'registry>, Stop<'account>> {
        let mut index = 0usize;
        loop {
            // The length comparison occurs even for an empty miss.
            let count = self.entries.iter().filter(|entry| entry.key().0 == query.role).count();
            admit(lane, natural_comparison(index, count))?;
            if index == count {
                return Ok(RegistryResolution::Unknown);
            }
            admit(lane, 1)?; // checked logical slot access
            let Some(entry) = self.entries.iter().filter(|entry| entry.key().0 == query.role).nth(index) else {
                return Err(host_stop(lane, "registry.slot"));
            };
            let (_, identifier, edition) = entry.key();
            admit(lane, natural_comparison(identifier.len(), query.identifier.len()))?;
            if identifier.len() == query.identifier.len() {
                let mut equal = true;
                for (left, right) in identifier
                    .as_bytes()
                    .chunks(1024)
                    .zip(query.identifier.as_bytes().chunks(1024))
                {
                    let block_work = left.len().checked_mul(3).ok_or_else(|| host_stop(lane, "registry.block"))?;
                    admit(
                        lane,
                        u64::try_from(block_work).map_err(|_| host_stop(lane, "registry.block"))?,
                    )?;
                    if left != right {
                        equal = false;
                        break;
                    }
                }
                if equal {
                    admit(lane, natural_comparison_u64(edition, query.semantic_edition))?;
                    if edition == query.semantic_edition {
                        return Ok(if entry.evidence_available() {
                            RegistryResolution::Admitted(entry)
                        } else {
                            RegistryResolution::EvidenceUnavailable
                        });
                    }
                }
            }
            admit(lane, natural_addition(index, 1))?;
            index = index.checked_add(1).ok_or_else(|| host_stop(lane, "registry.index"))?;
        }
    }
}

// Justified: selected-root preparation has not yet supplied the lookup caller.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "sig:cbor:selected-root-guide-root supplies the lookup caller")
)]
fn host_stop<'account>(lane: &Lane<'account>, phase: &'static str) -> Stop<'account> {
    lane.fail(OperationFailure::HostResourceFailure(HostResourceFailure {
        phase,
        requested: None,
    }))
}

// Justified: selected-root preparation has not yet supplied the lookup caller.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "sig:cbor:selected-root-guide-root supplies the lookup caller")
)]
fn admit<'account>(lane: &Lane<'account>, work: u64) -> Result<(), Stop<'account>> {
    lane.admit(
        "registry.resolve",
        PrimitiveCost {
            work: Count::from_u64(work),
            resolver_calls: Count::zero(),
            allocation_request_bytes: Count::zero(),
            storage_reservation_bytes: Count::zero(),
            proposed_depth: Count::zero(),
        },
    )?
    .start()
}

// Justified: selected-root preparation has not yet supplied the lookup caller.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "sig:cbor:selected-root-guide-root supplies the lookup caller")
)]
fn natural_width(value: u64) -> u64 {
    if value > u64::from(u32::MAX) { 2 } else { 1 }
}

// Justified: selected-root preparation has not yet supplied the lookup caller.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "sig:cbor:selected-root-guide-root supplies the lookup caller")
)]
fn natural_comparison_u64(left: u64, right: u64) -> u64 {
    1 + natural_width(left).max(natural_width(right))
}

// Justified: selected-root preparation has not yet supplied the lookup caller.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "sig:cbor:selected-root-guide-root supplies the lookup caller")
)]
fn natural_comparison(left: usize, right: usize) -> u64 {
    // A logical collection cannot exceed the host address space that backs it.
    if left > u32::MAX as usize || right > u32::MAX as usize {
        3
    } else {
        2
    }
}

// Justified: selected-root preparation has not yet supplied the lookup caller.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "sig:cbor:selected-root-guide-root supplies the lookup caller")
)]
fn natural_addition(left: usize, right: usize) -> u64 {
    natural_comparison(left, right)
}

#[cfg(test)]
mod tests {
    use pn_cbor_serde::account::{Allowance, Count, LaneAccount, begin};

    use super::{AdmittedRegistry, RegistryQuery, RegistryResolution, RegistryRole};

    /// ´test:unit:empty-registry-pays-one-length-comparison´
    #[test]
    fn empty_registry_pays_one_length_comparison() -> Result<(), &'static str> {
        // Base work of the one natural comparison of i = 0 with n = 0: 1 + max(1, 1) limbs, under
        // tab:execution:account-primitive-charges and dec:execution:account-logical-lookup.
        const LENGTH_COMPARISON_WORK: u64 = 2;
        // Administration of that one admission from zero counters: 32 * (1 + 5 + 5 + 5), under
        // alg:execution:account-administrative-charge and ex:execution:account-administrative-example.
        const ADMINISTRATION_WORK: u64 = 512;
        let registry = AdmittedRegistry::empty();
        assert_eq!(registry.entries.len(), 0);
        let mut account = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let lane = account.root().ok_or("a serial account supplies its root lane")?;
        let query = RegistryQuery {
            role: RegistryRole::Predicate,
            identifier: "unknown",
            semantic_edition: 0,
        };
        assert!(matches!(registry.resolve(&query, &lane), Ok(RegistryResolution::Unknown)));
        let report = account.finish();
        assert_eq!(
            report.usage.spent_or_peak.work,
            Count::from_u64(LENGTH_COMPARISON_WORK + ADMINISTRATION_WORK)
        );
        assert_eq!(report.usage.spent_or_peak.resolver_calls, Count::zero());
        assert_eq!(report.usage.spent_or_peak.allocation_request_bytes, Count::zero());
        assert_eq!(report.usage.spent_or_peak.storage_reservation_bytes, Count::zero());
        Ok(())
    }
}

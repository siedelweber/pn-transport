//! Host declarations before acquisition (´[DESIGN-def:operation:host-roles]´).

use pn_operation_account::Natural;

use crate::SourceEffect;

/// Delivery stated by the host (´[DESIGN-sig:operation:adapter-binding]´).
///
/// The source effect can be copied freely (´[DESIGN-sig:compatibility:public-bound-source]´).
/// The delivery kind can grow (´[DESIGN-sig:operation:adapter-binding]´).
/// Copying the delivery kind fails (´[DESIGN-verif:compatibility:public-held-value-contracts]´).
///
/// ```
/// use pn_adapters::SourceEffect;
/// fn twice(effect: SourceEffect) -> (SourceEffect, SourceEffect) { (effect, effect) }
/// ```
///
/// ```compile_fail,E0382
/// use pn_adapters::DeliveryKind;
/// fn twice(kind: DeliveryKind) -> (DeliveryKind, DeliveryKind) { (kind, kind) }
/// ```
///
/// `DeliveryKind` requires a default outside the package.
///
/// ```
/// use pn_adapters::DeliveryKind;
/// fn classify(value: DeliveryKind) -> u8 {
///     match value {
///         DeliveryKind::Portions => 0,
///         DeliveryKind::Resident => 1,
///         _ => 99,
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_adapters::DeliveryKind;
/// fn classify(value: DeliveryKind) -> u8 {
///     match value {
///         DeliveryKind::Portions => 0,
///         DeliveryKind::Resident => 1,
///     }
/// }
/// ```
#[non_exhaustive]
#[derive(Debug, PartialEq, Eq)]
pub enum DeliveryKind {
    /// Consecutive byte portions.
    Portions,
    /// Resident source batches or whole wire items.
    Resident,
}

/// Delivery and effect declarations for a source (´[DESIGN-sig:operation:adapter-binding]´).
#[derive(Debug, PartialEq, Eq)]
#[must_use]
pub struct SourceTerms {
    delivery: DeliveryKind,
    effect: SourceEffect,
}

impl SourceTerms {
    /// Records both declarations.
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn new(delivery: DeliveryKind, effect: SourceEffect) -> Self {
        Self { delivery, effect }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Replies {
    One,
    Session,
    Either,
}

/// Delivery and supported replies of a wire (´[DESIGN-sig:operation:adapter-binding]´).
#[derive(Debug, PartialEq, Eq)]
#[must_use]
pub struct WireTerms {
    delivery: DeliveryKind,
    replies: Replies,
}

impl WireTerms {
    /// Declares support for a single reply.
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn one(delivery: DeliveryKind) -> Self {
        Self {
            delivery,
            replies: Replies::One,
        }
    }

    /// Declares support for a receiving session.
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn session(delivery: DeliveryKind) -> Self {
        Self {
            delivery,
            replies: Replies::Session,
        }
    }

    /// Declares support for both reply forms.
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn either(delivery: DeliveryKind) -> Self {
        Self {
            delivery,
            replies: Replies::Either,
        }
    }
}

#[derive(Debug)]
struct Finite {
    // Justified: The storage call is built and its unit test reads this field.
    #[cfg_attr(not(test), expect(dead_code, reason = "Built calls store it and unit tests read it"))]
    semantic: &'static str,
    // Justified: The storage call is built and its unit test reads this field.
    #[cfg_attr(not(test), expect(dead_code, reason = "Built calls store it and unit tests read it"))]
    cost: &'static str,
    // Justified: The storage call is built and its unit test reads this field.
    #[cfg_attr(not(test), expect(dead_code, reason = "Built calls store it and unit tests read it"))]
    domain: &'static str,
    // Justified: The storage call is built and its unit test reads this field.
    #[cfg_attr(not(test), expect(dead_code, reason = "Built calls store it and unit tests read it"))]
    work: Natural,
    // Justified: The storage call is built and its unit test reads this field.
    #[cfg_attr(not(test), expect(dead_code, reason = "Built calls store it and unit tests read it"))]
    closing: Option<(&'static str, &'static str, Natural, Natural, Natural)>,
    // Justified: The storage call is built and its unit test reads this field.
    #[cfg_attr(not(test), expect(dead_code, reason = "Built calls store it and unit tests read it"))]
    result_octets: Option<Natural>,
}

/// The host selects the default contract or supplies finite terms (´[DESIGN-def:operation:host-roles]´).
#[derive(Debug, Default)]
#[must_use]
pub struct ConsumerAdapter {
    // Justified: The storage call is built and its unit test reads this field.
    #[cfg_attr(not(test), expect(dead_code, reason = "Built calls store it and unit tests read it"))]
    finite: Option<Finite>,
    assembly_bound: Option<Natural>,
    external_loan: bool,
    serial: bool,
}

impl ConsumerAdapter {
    /// States one work amount for productive calls. The closing tuple names the duty,
    /// its alternative, payload E and N, and close work. A resident byte source
    /// can state a separate payload limit per batch.
    /// The caller warrants finite computation and handling per advance apart from external waiting.
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn finite(
        semantic: &'static str,
        cost: &'static str,
        domain: &'static str,
        work: Natural,
        closing: Option<(&'static str, &'static str, Natural, Natural, Natural)>,
        result_octets: Option<Natural>,
    ) -> Self {
        Self {
            finite: Some(Finite {
                semantic,
                cost,
                domain,
                work,
                closing,
                result_octets,
            }),
            assembly_bound: None,
            external_loan: false,
            serial: false,
        }
    }

    /// States the bound on a resident batch or a whole item received in a session.
    /// A later call replaces the earlier bound (´[DESIGN-def:operation:host-roles]´).
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn assembly_bound(mut self, bound: Natural) -> Self {
        self.assembly_bound = Some(bound);
        self
    }

    /// Declares possible external use after completion or drop. Omission promises release by then (´[DESIGN-def:operation:host-roles]´).
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn external_loan(mut self) -> Self {
        self.external_loan = true;
        self
    }

    /// Declares intended effects. For a callable, omission promises discardable private work
    /// (´[DESIGN-dec:adapters:source-service]´).
    /// For an octet source this declaration conflicts with terms that state private work
    /// (´[DESIGN-sig:operation:adapter-binding]´).
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn serial(mut self) -> Self {
        self.serial = true;
        self
    }
}

#[cfg(test)]
impl ConsumerAdapter {
    pub(super) fn declares_serial(&self) -> bool {
        self.serial
    }
}

#[cfg(test)]
mod tests {
    //! Declared data alone (´[DESIGN-def:operation:host-roles]´).

    use super::{ConsumerAdapter, DeliveryKind, Natural, Replies, SourceEffect, SourceTerms, WireTerms};

    /// Private work and resident delivery stay distinct from the other operands.
    /// ´test:unit:terms-keep-delivery-and-role´
    #[test]
    fn terms_keep_delivery_and_role() {
        let terms = SourceTerms::new(DeliveryKind::Resident, SourceEffect::Private);
        assert_eq!(terms.delivery, DeliveryKind::Resident);
        assert_eq!(terms.effect, SourceEffect::Private);
        let one = WireTerms::one(DeliveryKind::Portions);
        let session = WireTerms::session(DeliveryKind::Resident);
        let either = WireTerms::either(DeliveryKind::Portions);
        assert_eq!(one.replies, Replies::One);
        assert_eq!(one.delivery, DeliveryKind::Portions);
        assert_eq!(session.replies, Replies::Session);
        assert_eq!(session.delivery, DeliveryKind::Resident);
        assert_eq!(either.replies, Replies::Either);
        assert_eq!(either.delivery, DeliveryKind::Portions);

        let other = SourceTerms::new(DeliveryKind::Portions, SourceEffect::Serial);
        assert_eq!(other.delivery, DeliveryKind::Portions);
        assert_eq!(other.effect, SourceEffect::Serial);
        assert_eq!(WireTerms::one(DeliveryKind::Resident).delivery, DeliveryKind::Resident);
        assert_eq!(WireTerms::session(DeliveryKind::Portions).delivery, DeliveryKind::Portions);
        assert_eq!(WireTerms::either(DeliveryKind::Resident).delivery, DeliveryKind::Resident);
    }

    /// Omitted operands and an explicit zero differ.
    /// ´test:unit:adapter-default-and-zero´
    #[test]
    fn adapter_default_and_zero() {
        let base = ConsumerAdapter::default();
        assert!(base.finite.is_none());
        assert!(base.assembly_bound.is_none());
        assert!(!base.external_loan);
        assert!(!base.serial);
        let stated = base.assembly_bound(Natural::from(0_u64));
        assert_eq!(stated.assembly_bound, Some(Natural::from(0_u64)));
        assert!(stated.finite.is_none());
        assert!(!stated.external_loan);
        assert!(!stated.serial);
    }

    /// Each finite operand survives independent changes to the declaration.
    /// ´test:unit:finite-terms-preserve-independent-data´
    #[test]
    fn finite_terms_preserve_independent_data() {
        let number: fn(u64) -> Natural = Natural::from;
        let adapter = ConsumerAdapter::finite(
            "read",
            "price",
            "domain",
            number(1),
            Some(("release", "once", number(2), number(3), number(4))),
            Some(number(5)),
        );
        assert!(adapter.assembly_bound.is_none());
        assert!(!adapter.serial);
        assert!(!adapter.external_loan);
        let last = adapter
            .assembly_bound(number(6))
            .external_loan()
            .assembly_bound(number(7))
            .serial();
        assert_eq!(last.assembly_bound, Some(number(7)));
        assert!(last.external_loan);
        assert!(last.serial);
        assert!(last.finite.is_some());
        if let Some(declared) = last.finite {
            assert_eq!(declared.semantic, "read");
            assert_eq!(declared.cost, "price");
            assert_eq!(declared.domain, "domain");
            assert_eq!(declared.work, number(1));
            assert_eq!(declared.closing, Some(("release", "once", number(2), number(3), number(4))));
            assert_eq!(declared.result_octets, Some(number(5)));
        }

        let bare = ConsumerAdapter::finite("write", "fixed", "other", number(0), None, None);
        assert!(
            bare.finite
                .is_some_and(|terms| terms.closing.is_none() && terms.result_octets.is_none())
        );
    }
}

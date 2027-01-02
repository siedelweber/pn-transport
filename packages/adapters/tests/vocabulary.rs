//! External matches and trait promises (´[DESIGN-verif:compatibility:public-alternative-controls]´)
//! (´[DESIGN-dec:compatibility:public-offered-traits]´) (´[DESIGN-dec:compatibility:public-thread-promises]´).
//! The cases check published alternatives and trait bounds on public carriers.

use pn_adapters::{
    AdapterConsumeClose, AdapterRelease, AdapterRetainedClose, AfterBatch, ByteSourceNext, ByteSourceSelection, CloseAuthority,
    Closed, ClosingForm, ConsumerAdapter, ContentKind, DeliveryForm, DeliveryKind, ExchangeNext, FramingStatus, MaterialStatus,
    OfferedBytes, RequestedName, RetainedBytes, Returned, SessionBinding, SinkLoan, SinkState, SourceEffect, SourceMember,
    SourceTerms, WireReplies, WireRequest, WireTerms,
};
use pn_operation_account::Natural;

struct Opaque;

/// Debugging a carrier needs no text from an author.
/// ´test:integration:carrier-bounds-preserve-opaque-values´
#[test]
fn carrier_bounds_preserve_opaque_values() {
    fn printable<T: core::fmt::Debug>() {}
    fn shared<T: core::fmt::Debug + Send + Sync>() {}
    fn comparable<T: core::fmt::Debug + Send + Sync + Eq>() {}
    fn copied<T: core::fmt::Debug + Send + Sync + Eq + Copy>() {}

    copied::<ContentKind>();
    copied::<CloseAuthority>();
    copied::<MaterialStatus>();
    copied::<FramingStatus>();
    copied::<SourceEffect>();
    comparable::<SinkState>();
    comparable::<ClosingForm>();
    comparable::<DeliveryKind>();
    comparable::<DeliveryForm>();
    comparable::<WireReplies>();
    comparable::<AdapterConsumeClose>();
    comparable::<AdapterRetainedClose>();
    comparable::<AdapterRelease>();
    comparable::<SourceTerms>();
    comparable::<WireTerms>();
    printable::<SinkLoan<'_, Opaque>>();
    shared::<Returned<Opaque, Opaque>>();
    shared::<ByteSourceNext<Opaque, Opaque, Opaque, Opaque>>();
    shared::<AfterBatch<Opaque, Opaque>>();
    shared::<ExchangeNext<Opaque, Opaque, Opaque>>();
    shared::<Closed<Opaque, Opaque>>();
    shared::<SourceMember<Opaque, Opaque>>();
    shared::<ByteSourceSelection<'_, Opaque>>();
    shared::<RequestedName<'_>>();
    shared::<ConsumerAdapter>();
    shared::<RetainedBytes>();
    shared::<OfferedBytes<'_>>();
    shared::<WireRequest<'_>>();
    shared::<SessionBinding>();
}

/// Each declared case has its own match arm for `Returned`.
/// ´test:integration:returned-keeps-each-case´
#[test]
fn returned_keeps_each_case() {
    fn classify(value: &Returned<u8, u8>) -> u8 {
        match value {
            Returned::Original(_) => 0,
            Returned::Session(_) => 1,
            Returned::Nothing => 2,
        }
    }

    assert_eq!(classify(&Returned::Original(1)), 0, "Returned case 0");
    assert_eq!(classify(&Returned::Session(2)), 1, "Returned case 1");
    assert_eq!(classify(&Returned::Nothing), 2, "Returned case 2");
}

/// Each declared case has its own match arm for `ByteSourceNext`.
/// ´test:integration:byte-source-next-keeps-each-case´
#[test]
fn byte_source_next_keeps_each_case() {
    fn classify(value: &ByteSourceNext<u8, u8, u8, u8>) -> u8 {
        match value {
            ByteSourceNext::Portion { .. } => 0,
            ByteSourceNext::Batch { .. } => 1,
            ByteSourceNext::End { .. } => 2,
            _ => 99,
        }
    }

    assert_eq!(
        classify(&ByteSourceNext::Portion { octets: 1, evidence: 2 }),
        0,
        "ByteSourceNext case 0"
    );
    assert_eq!(
        classify(&ByteSourceNext::Batch {
            members: vec![],
            evidence: 3,
            after: AfterBatch::Continues(4)
        }),
        1,
        "ByteSourceNext case 1"
    );
    assert_eq!(classify(&ByteSourceNext::End { scope: 5 }), 2, "ByteSourceNext case 2");
}

/// Each declared case has its own match arm for `AfterBatch`.
/// ´test:integration:after-batch-keeps-each-case´
#[test]
fn after_batch_keeps_each_case() {
    fn classify(value: &AfterBatch<u8, u8>) -> u8 {
        match value {
            AfterBatch::Continues(_) => 0,
            AfterBatch::Ends(_) => 1,
            _ => 99,
        }
    }

    assert_eq!(classify(&AfterBatch::Continues(1)), 0, "AfterBatch case 0");
    assert_eq!(classify(&AfterBatch::Ends(2)), 1, "AfterBatch case 1");
}

/// Each declared case has its own match arm for `ExchangeNext`.
/// ´test:integration:exchange-next-keeps-each-case´
#[test]
fn exchange_next_keeps_each_case() {
    fn classify(value: &ExchangeNext<u8, u8, u8>) -> u8 {
        match value {
            ExchangeNext::Material { .. } => 0,
            ExchangeNext::Terminal { .. } => 1,
            _ => 99,
        }
    }

    assert_eq!(
        classify(&ExchangeNext::Material {
            octets: 1,
            status: MaterialStatus::Partial,
            evidence: 2,
            continuation: None
        }),
        0,
        "ExchangeNext case 0"
    );
    assert_eq!(
        classify(&ExchangeNext::Terminal {
            octets: None,
            framing: FramingStatus::Complete,
            evidence: 3
        }),
        1,
        "ExchangeNext case 1"
    );
}

/// Each declared case has its own match arm for `SinkState`.
/// ´test:integration:sink-state-keeps-each-case´
#[test]
fn sink_state_keeps_each_case() {
    fn classify(value: &SinkState) -> u8 {
        match value {
            SinkState::Ready => 0,
            SinkState::Entered => 1,
            SinkState::Ended => 2,
            SinkState::Failed => 3,
            _ => 99,
        }
    }

    assert_eq!(classify(&SinkState::Ready), 0, "SinkState case 0");
    assert_eq!(classify(&SinkState::Entered), 1, "SinkState case 1");
    assert_eq!(classify(&SinkState::Ended), 2, "SinkState case 2");
    assert_eq!(classify(&SinkState::Failed), 3, "SinkState case 3");
}

/// Each declared case has its own match arm for `ClosingForm`.
/// ´test:integration:closing-form-keeps-each-case´
#[test]
fn closing_form_keeps_each_case() {
    fn classify(value: &ClosingForm) -> u8 {
        match value {
            ClosingForm::ConsumeClose => 0,
            ClosingForm::RetainedClose => 1,
            ClosingForm::Release => 2,
            _ => 99,
        }
    }

    assert_eq!(classify(&ClosingForm::ConsumeClose), 0, "ClosingForm case 0");
    assert_eq!(classify(&ClosingForm::RetainedClose), 1, "ClosingForm case 1");
    assert_eq!(classify(&ClosingForm::Release), 2, "ClosingForm case 2");
}

/// Each declared case has its own match arm for `DeliveryKind`.
/// ´test:integration:delivery-kind-keeps-each-case´
#[test]
fn delivery_kind_keeps_each_case() {
    fn classify(value: &DeliveryKind) -> u8 {
        match value {
            DeliveryKind::Portions => 0,
            DeliveryKind::Resident => 1,
            _ => 99,
        }
    }

    assert_eq!(classify(&DeliveryKind::Portions), 0, "DeliveryKind case 0");
    assert_eq!(classify(&DeliveryKind::Resident), 1, "DeliveryKind case 1");
}

/// Each declared case has its own match arm for `DeliveryForm`.
/// ´test:integration:delivery-form-keeps-each-case´
#[test]
fn delivery_form_keeps_each_case() {
    fn classify(value: &DeliveryForm) -> u8 {
        match value {
            DeliveryForm::Portions { .. } => 0,
            DeliveryForm::Resident { .. } => 1,
            _ => 99,
        }
    }

    assert_eq!(
        classify(&DeliveryForm::Portions {
            range: Natural::from(1_u64)
        }),
        0,
        "DeliveryForm case 0"
    );
    assert_eq!(
        classify(&DeliveryForm::Resident { assembly_bound: None }),
        1,
        "DeliveryForm case 1"
    );
}

/// Each declared case has its own match arm for `SourceEffect`.
/// ´test:integration:source-effect-keeps-each-case´
#[test]
fn source_effect_keeps_each_case() {
    fn classify(value: SourceEffect) -> u8 {
        match value {
            SourceEffect::Private => 0,
            SourceEffect::Serial => 1,
            _ => 99,
        }
    }

    assert_eq!(classify(SourceEffect::Private), 0, "SourceEffect case 0");
    assert_eq!(classify(SourceEffect::Serial), 1, "SourceEffect case 1");
}

/// Each declared case has its own match arm for `WireReplies`.
/// ´test:integration:wire-replies-keeps-each-case´
#[test]
fn wire_replies_keeps_each_case() {
    fn classify(value: &WireReplies) -> u8 {
        match value {
            WireReplies::One => 0,
            WireReplies::Session => 1,
            _ => 99,
        }
    }

    assert_eq!(classify(&WireReplies::One), 0, "WireReplies case 0");
    assert_eq!(classify(&WireReplies::Session), 1, "WireReplies case 1");
}

/// Each declared case has its own match arm for `ContentKind`.
/// ´test:integration:content-kind-keeps-each-case´
#[test]
fn content_kind_keeps_each_case() {
    fn classify(value: ContentKind) -> u8 {
        match value {
            ContentKind::Cbor => 0,
            ContentKind::Sdl => 1,
            ContentKind::Operation => 2,
        }
    }

    assert_eq!(classify(ContentKind::Cbor), 0, "ContentKind case 0");
    assert_eq!(classify(ContentKind::Sdl), 1, "ContentKind case 1");
    assert_eq!(classify(ContentKind::Operation), 2, "ContentKind case 2");
}

/// Each declared case has its own match arm for `CloseAuthority`.
/// ´test:integration:close-authority-keeps-each-case´
#[test]
fn close_authority_keeps_each_case() {
    fn classify(value: CloseAuthority) -> u8 {
        match value {
            CloseAuthority::Unentered => 0,
            CloseAuthority::Entered => 1,
            CloseAuthority::Ended => 2,
        }
    }

    assert_eq!(
        classify(pn_operation_account::CloseAuthority::Unentered),
        0,
        "CloseAuthority case 0"
    );
    assert_eq!(classify(CloseAuthority::Entered), 1, "CloseAuthority case 1");
    assert_eq!(classify(CloseAuthority::Ended), 2, "CloseAuthority case 2");
}

/// Each declared case has its own match arm for `MaterialStatus`.
/// ´test:integration:material-status-keeps-each-case´
#[test]
fn material_status_keeps_each_case() {
    fn classify(value: MaterialStatus) -> u8 {
        match value {
            MaterialStatus::Partial => 0,
            MaterialStatus::Complete => 1,
        }
    }

    assert_eq!(classify(MaterialStatus::Partial), 0, "MaterialStatus case 0");
    assert_eq!(classify(MaterialStatus::Complete), 1, "MaterialStatus case 1");
}

/// Each declared case has its own match arm for `FramingStatus`.
/// ´test:integration:framing-status-keeps-each-case´
#[test]
fn framing_status_keeps_each_case() {
    fn classify(value: FramingStatus) -> u8 {
        match value {
            FramingStatus::Complete => 0,
            FramingStatus::Incomplete => 1,
        }
    }

    assert_eq!(classify(FramingStatus::Complete), 0, "FramingStatus case 0");
    assert_eq!(classify(FramingStatus::Incomplete), 1, "FramingStatus case 1");
}

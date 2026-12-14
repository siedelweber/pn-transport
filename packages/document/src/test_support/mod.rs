//! Document-owned controls for admitted operations.

#[cfg(feature = "hash-protocol")]
// Justified: This support leaf remains unused outside tests until admitted sessions consume its recorder.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "req:adapters:hash-guide-support reserves this leaf for document admission controls"
    )
)]
pub(crate) mod hash_admission;

//! Independently reviewed primitive vectors for transport tests.
#![warn(missing_docs, missing_debug_implementations)]

/// A literal input and its expected primitive outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vector {
    /// Stable suite and case identity.
    pub id: &'static str,
    /// Normative reasons for the expectation.
    pub grounds: &'static [&'static str],
    /// Normative source or independently reviewed derivation.
    pub source: &'static str,
    /// Contract or suite whose edition applies.
    pub identifier: &'static str,
    /// Major, minor and patch edition of the contract.
    pub edition: [u32; 3],
    /// Exact input bytes.
    pub input: &'static [u8],
    /// Independently fixed result.
    pub expected: Expected,
}

/// An exact primitive result or a fixed refusal identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expected {
    /// Exact output bytes.
    Bytes(&'static [u8]),
    /// One independently fixed refusal.
    Refusal(&'static str),
    /// Named primitive output fields.
    Fields(&'static [Field]),
}

/// One named primitive output field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Field {
    /// Field identity.
    pub name: &'static str,
    /// Exact field bytes.
    pub value: &'static [u8],
}

/// RFC 8949 canonical and independently fixed refusal vectors.
pub mod cbor;

/// Independently fixed name-algorithm byte vectors.
pub mod names;

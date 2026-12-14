use crate::{ByteAlgorithm, ByteHashState, Hasher};
use core::fmt;

/// Selects ordinary unkeyed BLAKE3 with a 32-byte result.
#[derive(Debug)]
pub struct Blake3Algorithm;

/// One independent ordinary BLAKE3 byte sequence.
pub struct Blake3State {
    state: blake3::Hasher,
}

impl fmt::Debug for Blake3State {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("Blake3State")
    }
}

impl ByteAlgorithm for Blake3Algorithm {
    type Digest = [u8; 32];
    type Error = core::convert::Infallible;
    type State = Blake3State;
    const ID: &'static str = "io.github.siedelweber.pntransport.blake332";
    const OUTPUT_LEN: usize = 32;

    fn start() -> Result<Self::State, Self::Error> {
        Ok(Blake3State {
            state: blake3::Hasher::new(),
        })
    }
}

impl ByteHashState for Blake3State {
    type Digest = [u8; 32];
    type Error = core::convert::Infallible;

    fn write(&mut self, bytes: &[u8]) -> Result<(), Self::Error> {
        self.state.update(bytes);
        Ok(())
    }

    fn finish(self) -> Result<Self::Digest, Self::Error> {
        Ok(*self.state.finalize().as_bytes())
    }
}

/// Ordinary-mode BLAKE3 implementation of the byte-hashing protocol.
pub struct Blake3Hasher {
    state: blake3::Hasher,
}

impl Blake3Hasher {
    /// Creates an empty ordinary-mode hasher.
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: blake3::Hasher::new(),
        }
    }
}

impl Default for Blake3Hasher {
    fn default() -> Self {
        Self::new()
    }
}

impl Hasher for Blake3Hasher {
    fn write(&mut self, bytes: &[u8]) {
        self.state.update(bytes);
    }

    fn finish(&self) -> [u8; 32] {
        *self.state.finalize().as_bytes()
    }
}

impl fmt::Debug for Blake3Hasher {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Blake3Hasher")
    }
}

/// The optional ordinary-mode implementation.
pub type DefaultHasher = Blake3Hasher;

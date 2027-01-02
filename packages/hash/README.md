# Hash protocol · `guide:hash:overview`

**Definition (Built byte interface)** · `def:hash:built-byte-interface` Outside implementations of `ByteAlgorithm` and `ByteHashState` declare their own identifier, error and fixed digest length. The optional `blake3` backend computes ordinary unkeyed BLAKE3 with a 32-byte result and still uses the procedure identifier `io.github.siedelweber.pntransport.blake332` for its algorithm (`[DESIGN-dec:composition:supplied-byte-algorithm-identifier]`). Its vectors are in [ordinary_vectors.rs](tests/ordinary_vectors.rs).

**Definition (Legacy finish)** · `def:hash:legacy` Each `NameRecipe` uses a state that implements `Hasher`. The built `Hash` and `Hasher` route retains its repeatable 32-byte finish. The `std-adapter` feature projects that result to `u64` and confers no document identity.

**Definition (Supplied algorithm)** · `def:hash:supplied` The typed hash binding in `pn-adapters` requires the byte protocol of a supplied algorithm. Naming still uses `Hasher` (`def:hash:legacy`). `admit_supplied` checks the declaration of a `ByteAlgorithm` with its `ByteHashState` (`def:hash:built-byte-interface`) and computes no name. Authors can implement `protocol::Algorithm` and `protocol::State` without selecting BLAKE3. The two shared implementations await their bodies (`[DESIGN-dec:adapters:supplied-hash]`).

**Definition (Fixed digest)** · `def:hash:fixed` With `blake3`, `fixed::digest` declares a call for the byte function `io.github.siedelweber.pntransport.blake3-32` (`[DESIGN-dec:composition:supplied-byte-algorithm-identifier]`). The result readers are built. Computation and refusal text await their bodies (`[DESIGN-dec:adapters:plain-fixed-digest]`).

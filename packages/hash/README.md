# Hash protocol · `guide:hash:overview`

**Definition (Independent hash protocol)** · `def:hash:protocol` The built hash protocol currently exposes a non-resetting 32-byte finish, an optional ordinary BLAKE3 backend and a short standard-hasher adapter. The target independent contract additionally identifies algorithms and permits their different fixed digest lengths. The standard adapter remains an implementation adapter and confers no document identity (`[PNTRANSPORT-rule:composition:minimal-hashing-contract]`).

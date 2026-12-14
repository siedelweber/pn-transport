//! Structural alternative selection at interpretation-bearing contract positions.
//!
//! The opaque alternative plan and its candidate roster join here once selected-root
//! preparation supplies the prepared arm, contract identity and plan binding they retain.

/// One arm's zero-based ordinal within its retained plan.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct BranchId {
    ordinal: usize,
}

impl BranchId {
    /// Return this branch's zero-based position in its plan.
    #[must_use]
    pub fn ordinal(self) -> usize {
        self.ordinal
    }
}

#[cfg(test)]
mod tests {
    use super::BranchId;

    /// ´test:unit:branch-ordinal-returns-its-position´
    #[test]
    fn branch_ordinal_returns_its_position() {
        let branches = [BranchId { ordinal: 0 }, BranchId { ordinal: 1 }, BranchId { ordinal: 2 }];
        assert_eq!(branches.map(BranchId::ordinal), [0, 1, 2]);
    }
}

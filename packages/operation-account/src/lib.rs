//! Exact quantities, account selections, supplier publications, occurrence
//! coordinates and the shared vocabulary of findings (´[DESIGN-dec:operation:vocabulary-and-provider-home]´).
//!
//! A limit gives permission. The host states an initial amount for work or
//! invocations. It counts as spent and certifies no earlier work
//! (´[DESIGN-dec:execution:entry-initial-spent]´). A raise adds permission on the same account.
//!
//! A supplier publishes a cost identity, a domain and the terms of a formula.
//! The publication describes the terms without evaluating them
//! (´[DESIGN-sig:adapters:supplier-publication]´).

mod numbers;
mod publication;

pub use numbers::{Allowance, Dimension, HostWorkEntry, InitialSpent, Limit, Natural, Raise, SizeRefusal};
pub use publication::{CostFormula, SupplierPublication};

mod judgment;
mod occurrence;
mod place;

pub use judgment::{CoverageStatus, Disposition, EntryRole, InvalidDescription, Judgment};
pub use occurrence::{Occurrence, PathStep, RootLevel, SubjectRoot};
pub use place::{EventPlace, ItemPlace, QuestionOrder, SettledPlace};

// Justified: Only signatures awaiting their bodies call this function.
#[expect(clippy::unimplemented, reason = "Formatting and comparisons await their bodies")]
fn unwritten<T>(_operands: T) -> ! {
    unimplemented!()
}

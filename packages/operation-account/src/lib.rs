//! Exact quantities, account selections and supplier publications shared by
//! facilities with accounted entries (´[DESIGN-dec:operation:vocabulary-and-provider-home]´).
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

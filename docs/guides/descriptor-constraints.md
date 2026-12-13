# Descriptors and local constraints · `guide:constraints:descriptor-constraints`

**Explanation (Specified change)** · `expl:constraints:guide-boundary` This guide specifies the `pn-document` descriptor preparation and input-local checking change designed by (`spec:constraints:descriptor-design`) at source revision `ba1577d1bcc91f41109a75baf3bfbc4a23a57abd`, on the adopted basis `110babf51645ad03ab200ffdb35acf4560b4ebb1`. It does not assert that the described code or evidence exists in the current tree; the implementation record is (`tab:transport:implementation-gaps`). The selected contract owns the `.pn` descriptor and its exact text. Construction and reading must apply the same prepared obligations before exposing an accepted value. Supplied associations and external predicates retain their separate admission boundaries (`rule:cbor:bound-constraint-extensions`), (`rule:practice:development-order`).

## Interface contract · `sec:constraints:guide-interface`

**Definition (Fixed descriptor data and outcomes)** · `def:constraints:guide-fixed-interface` The data contract is the edition-one literal grammar in (`listing:constraints:descriptor-edition-one-cddl`): header `["io.github.siedelweber.pntransport.constraints", 1, ...]`, an optional bindings array, and one nonempty obligations array. The complete operator, grammar, comparator, path and identifier roster is that listing and (`tab:constraints:descriptor-identifier-entries`). The `association` reference is exactly a 32-byte digest under the fixed BLAKE3-32 reproducible name type, not a tuple. The outcome classes `Holds`, `Fails`, `OperandFailure`, `Malformed`, `Ambiguous`, `Unsupported`, `EvidenceUnavailable` and `Unfinished` are fixed by (`tab:constraints:descriptor-outcomes`); `InvalidContract` is a preparation refusal. That design fixes the two operations and delegates their exact Rust names and storage layout to this guide (`sig:constraints:descriptor-preparation-interface`), so the declarations below that render it freeze with this guide (`dec:transport:component-guide-boundary`), (`def:practice:document-stages`).

**Table (Consumed contracts)** · `tab:constraints:guide-imports` These imports determine the Rust join. An accepted provider section fixes only the declarations it itself calls fixed; it does not freeze a proposed declaration inside that section (`rule:practice:development-order`).

|Provider and accepted section|Used contract and dependent status|
|-----------------------------|----------------------------------|
|`docs/guides/allowance-extents.md`, (`sec:execution:allowance-guide-interface`), accepted at `92944ce16fc6685d1c997dbb3d480d5dafb6d139`, and the Accounting design's concrete declarations at `13fe81965e5eb6f51f0fae4028938fd1e5efa085`|`pn_cbor_serde::account::{Allowance, Ceilings, begin, Count}` and the seven failure-class names are fixed by the guide (`sig:execution:allowance-guide-selection`), (`sig:execution:allowance-guide-failure-fixed`). `Context`, `ClosingLease`, `Stop`, `FailureClass`, the closing hold and its `close`, and allocation admission are fixed by (`sig:execution:account-capability-interface`) and (`listing:execution:account-capability-types`); the failure carrier by (`sig:execution:account-error-interface`); and `pn_cbor_serde::extents::check_prefix` by (`sig:cbor:account-extent-interface`) and (`dec:cbor:account-extent-seam`). Unresolved: the account receiver form. Settles with (`sig:execution:account-capability-interface`) and (`listing:cbor:native-values-operations`).|
|`docs/testing.md`, (`sec:testing:shared-interface`), accepted at `92944ce16fc6685d1c997dbb3d480d5dafb6d139`|Static `pn_transport_test_fixtures::{Vector, Expected, Field}` and the fixture contract, and the codec's `pn_cbor_serde::test_support` recorder spellings `AccountProbe` and `AllocationPlan`, whose recorder points and snapshot the Accounting design fixes (`sig:execution:account-recorder-interface`). `Site`, `Event`, `EventKind`, `Trace`, `SetupFailure`, `Finding`, `Coverage` and `Inspection` are owner-local shapes that `pn-document` repeats in its own `test_support` module under a non-default `test-support` feature; neither exists at this revision, and this guide requests them of the `pn-document` package integration writer in (`alg:constraints:guide-shared-requests`) (`def:testing:shared-vector`), (`def:testing:shared-events`), (`def:testing:shared-inspection`), (`sig:testing:shared-account`).|
|`docs/guides/testing-tools.md`, (`sec:testing:tools-interface`), accepted at `92944ce16fc6685d1c997dbb3d480d5dafb6d139`|No Rust API; use its admitted tool, source and lint policy. Tool qualification remains an evidence gate (`def:testing:tools-interface`).|
|`docs/guides/testing-entry.md`, accepted at `92944ce16fc6685d1c997dbb3d480d5dafb6d139`|No descriptor API; use its measured entry only for targets that exist. Its command selection is a verification contract, not passing evidence (`sec:testing:entry-interface`).|
|Selected-root checking guide, `docs/guides/selected-root-checking.md`, Interface contract not yet accepted|`crate::evaluation::root::{PreparedContract, RootSelector, CheckedView, ContractIdentity}`. Unresolved: the prepared contract, root selector, two-lifetime checked view and contract identity types. Settles with (`sig:cbor:foundation-root-interface`). This guide declares none of them and creates no substitute selector (`rule:cbor:selected-root-evaluation`), (`rule:cbor:unambiguous-structural-alternatives`).|
|`docs/guides/structural-selection.md`, (`sig:cbor:structural-guide-selection`), landed at `7521d5cba3bdec38d614bb10a7bbc9325c155e98`|`pn_document::evaluation::alternatives::{SelectedAlternative, SelectionFailure, BranchId, select_alternative}`: the complete-candidate selection and selected-arm handle that `unique-alternative`, branch labels and `for-type` consume, fixed by (`sig:cbor:structural-guide-selection`) (`req:cbor:structural-guide-consumer-joins`).|
|Native values guide, `docs/guides/native-values.md`, Interface contract not yet accepted|`pn_cbor_serde::value::native::ValuePath`, the structural path a child view retains, is a finding's value position; this guide declares no second position type, and a descriptor path stays an authored selector (`def:constraints:descriptor-paths`). Unresolved: the value path type. Settles with (`def:cbor:native-values-retained-context`).|
|Declared-names guide, `docs/guides/declared-names.md`, Interface contract not yet accepted|`pn_document::SubjectOrigin`, the origin a finding retains for an association operand (`def:constraints:descriptor-truth-and-locations`). It is declared in `name.rs` outside the `naming` feature gate, reached inside the crate as `crate::name::SubjectOrigin` and re-exported ungated at the crate root, as `packages/document/src/lib.rs` re-exports its other chosen `name` items, so the constraints module imports it without `naming`. Unresolved: the subject origin type. Settles with (`sig:composition:naming-reading`).|
|`docs/guides/cddl-serde.md`, landed at `f47efcb1f2fd40600a46842a2aa6e230d35cf65c`|`pn_cddl_serde::Span` and the model arena (`sig:cddl:guide-model`), `ParsedCddl::node_span` (`sig:cddl:guide-text`) and `decode_literal` (`sig:cddl:guide-failure`), through which the descriptor owner extracts each `.pn` operand (`dec:cddl:typed-document-interface`). This guide declares no second span type. Alias resolution inside an operand: Unresolved. Settles with (`impl:constraints:descriptor-reuse`) and (`dec:cddl:typed-document-interface`).|

**Signature (Account declarations consumed)** · `sig:constraints:guide-account-selection` The accepted account guide fixes these selection declarations and seven failure-class names in `pn_cbor_serde::account`, and the Accounting design fixes the context, capability, stop and failure declarations this guide imports beside them. The descriptor takes the same context selected by `begin`, without deriving another allowance from its own inputs. Leases borrow that context, so a retained descriptor result keeps its lease and the account outlives it (`sig:execution:allowance-guide-selection`), (`sig:execution:allowance-guide-failure-fixed`), (`sig:execution:account-capability-interface`), (`sig:execution:account-error-interface`).

```rust
// pn_cbor_serde::account; accepted selection declarations
pub use crate::count::Count;
pub enum Allowance { Bounded(Ceilings), Unbounded }
pub struct Ceilings {
    pub work: Count,
    pub resolver_calls: Count,
    pub allocation_request_bytes: Count,
    pub storage_reservation_bytes: Count,
    pub depth: Count,
}
pub fn begin(allowance: Option<Allowance>) -> Context;
// Fixed OperationFailure class names: Exhausted, Malformed, Nonconforming,
// Unsupported, EvidenceUnavailable, AdapterContractViolation, HostResourceFailure.
// Imported as the Accounting design declares them: Context, ClosingLease<'a>,
// Stop<'a>, FailureClass, Context::hold_close, ClosingLease::{enlarge, settle, close},
// admit_allocation, and pn_cbor_serde::extents::check_prefix.
```

**Signature (Provided preparation and checking)** · `sig:constraints:guide-prepared-interface` The design fixes `prepare_descriptor(exact_contract, selected_root, registry, context) -> PreparedDescriptor` with a data-only required-capabilities list, and `check_constraints(view, prepared, supplied_associations, context) -> ConstraintOutcome`; prepared plans bind borrowed input, contract and subject lifetimes independently, and exact Rust names and storage layout are left to this guide (`sig:constraints:descriptor-preparation-interface`). The `pn_document::evaluation::constraints` declarations below are **frozen** with this guide: their names, module path, lifetimes, field and variant spellings and derives. The one exception is the `SelectedRoot` refusal reason, which is **proposed** under (`open:constraints:guide-selected-root`). For `prepare_descriptor` and `check_constraints`, whose parameter types join unresolved providers, the freeze covers each signature's name, parameter roles and order, and result class; a field whose type is a provider's item keeps its frozen name and joins that provider as stated in (`cav:constraints:guide-open-joins`). The input view, contract and supplied subjects have the independent lifetimes `'value`, `'contract` and `'subjects`, and the account lifetime `'account` is that of the leases a retained result holds. `PreparedDescriptor` borrows the exact prepared contract; it owns the typed plan, the capability list and the closing lease for their storage, and neither stores an instance view nor executes a supplier. The eight `ConstraintOutcome` variants render the outcome classes of (`tab:constraints:descriptor-outcomes`). A located outcome carries one `Diagnosis`, which owns its finding and the closing lease for that finding's storage; `Fails` therefore always names the failed outer obligation, and an `or` reports its branch descent in `branches` or marks it omitted in `branches_omitted` (`alg:constraints:descriptor-diagnostic-descent`). A finding names positions by the codec's value path and carries no input bytes, so no outcome borrows the checked view or a temporary decoder buffer. `Unfinished` carries the account's `Stop` and only for the classes that table assigns to it: exhaustion, cancellation, source or storage failure, host resource failure and adapter contract violation; an instance refusal never travels through it. Failure leaves the input view and prepared contract with their caller; the account retains spent work and its latch. Ordinary drop of a retained descriptor or diagnosis settles its prepaid release through its lease, and the consuming `close` returns the retained closing failure. Holding a lease, neither type is `Send` or `Sync` (`dec:execution:account-capability-limits`), (`dec:execution:account-cleanup-reservation`). No `pn-document` feature gate is added: its existing codec dependency enables `value`, and `SubjectOrigin` is imported as `crate::name::SubjectOrigin`, public as `pn_document::SubjectOrigin` and declared outside the `naming` gate, so the module compiles in the default feature selection (`sig:composition:naming-reading`).

```rust
// pn_document::evaluation::constraints; frozen except the marked SelectedRoot reason
use pn_cbor_serde::account::{ClosingLease, Context, Stop};
use pn_cbor_serde::value::native::ValuePath;
use pn_cddl_serde::Span;
use crate::evaluation::root::{CheckedView, ContractIdentity, PreparedContract, RootSelector};
use crate::name::SubjectOrigin;
// AdmittedConstraintRegistry and SuppliedAssociations: unresolved join points.

#[derive(Debug)]
pub struct PreparedDescriptor<'contract, 'account> {
    contract: &'contract PreparedContract<'contract>,
    plan: DescriptorPlan,
    required: Vec<RequiredCapability>,
    close: ClosingLease<'account>,
}
#[derive(Debug)]
pub struct RequiredCapability {
    pub identifier: String,
    pub edition: u64,
    pub span: Span,
    pub kind: CapabilityKind,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapabilityKind { Vocabulary, Operator, Grammar, Comparator, Association, Predicate }
#[derive(Debug)]
pub enum PrepareDescriptorFailure<'account> {
    InvalidContract { span: Span, reason: InvalidDescriptorReason },
    Unsupported(UnsupportedItem),
    EvidenceUnavailable(RequiredCapability),
    Unfinished(Stop<'account>),
}
#[derive(Debug)]
pub enum UnsupportedItem {
    Capability(RequiredCapability),
    Construct { span: Span },
    Labeling { binding: String, span: Span },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InvalidDescriptorReason {
    Header, Shape, Arity, Literal, Nonsingleton, AliasCycle, NaturalSpelling, Identifier,
    LocalIdSyntax, DuplicateId, UnknownBinding, TypeName, OperandSort, Width, BitIndex,
    SelectorMembers, Selector, DependencyCycle,
    SelectedRoot, // proposed under open:constraints:guide-selected-root
}
#[derive(Debug)]
pub enum LocalId { Check(String), Binding(String) }
#[derive(Debug)]
pub struct ConstraintFinding<'contract, 'subjects> {
    pub contract: &'contract ContractIdentity,
    pub descriptor_span: Span,
    pub local_id: LocalId,
    pub operator: String,
    pub positions: Vec<ValuePath>,
    pub subject: Option<SubjectOrigin<'subjects>>,
    pub branches: Vec<ConstraintFinding<'contract, 'subjects>>,
    pub branches_omitted: bool,
}
#[derive(Debug)]
pub struct Diagnosis<'contract, 'subjects, 'account> {
    pub finding: ConstraintFinding<'contract, 'subjects>,
    close: ClosingLease<'account>,
}
#[derive(Debug)]
pub enum ConstraintOutcome<'contract, 'subjects, 'account> {
    Holds,
    Fails(Diagnosis<'contract, 'subjects, 'account>),
    OperandFailure(Diagnosis<'contract, 'subjects, 'account>),
    Malformed(Diagnosis<'contract, 'subjects, 'account>),
    Ambiguous(Diagnosis<'contract, 'subjects, 'account>),
    Unsupported(Diagnosis<'contract, 'subjects, 'account>),
    EvidenceUnavailable(Diagnosis<'contract, 'subjects, 'account>),
    Unfinished(Stop<'account>),
}
pub fn prepare_descriptor<'contract, 'account>(
    exact_contract: &'contract PreparedContract<'contract>,
    selected_root: &RootSelector,
    registry: &AdmittedConstraintRegistry,
    context: &'account Context,
) -> Result<PreparedDescriptor<'contract, 'account>, PrepareDescriptorFailure<'account>>;
pub fn check_constraints<'value, 'contract, 'subjects, 'account>(
    view: &CheckedView<'value, 'contract>,
    prepared: &PreparedDescriptor<'contract, '_>,
    supplied_associations: &SuppliedAssociations<'subjects>,
    context: &'account Context,
) -> ConstraintOutcome<'contract, 'subjects, 'account>;
impl<'account> PreparedDescriptor<'_, 'account> {
    pub fn required_capabilities(&self) -> &[RequiredCapability];
    pub fn close(self) -> Result<(), Stop<'account>>;
}
impl<'account> Diagnosis<'_, '_, 'account> {
    pub fn close(self) -> Result<(), Stop<'account>>;
}
```

**Table (Invalid-definition reasons)** · `tab:constraints:guide-invalid-reasons` Each frozen `InvalidDescriptorReason` variant names one invalid-definition condition of the design; an unknown token, an unimplemented header edition and an unassignable labeling are `Unsupported`, never one of these.

|Variant|Invalid-definition condition|
|-------|----------------------------|
|`Header`|The descriptor does not begin with an identifier and an unsigned edition (`def:constraints:descriptor-vocabulary-identity`).|
|`Shape`|Extra descriptor fields, a second obligations array or an empty obligations array (`def:constraints:descriptor-well-formedness`), (`listing:constraints:descriptor-edition-one-cddl`).|
|`Arity`|Bad arity for a known token (`def:constraints:descriptor-static-types`).|
|`Literal`|An operand outside the singleton literal subset, or an integer literal that does not fit its CBOR major-type argument (`def:constraints:descriptor-literal-reading`), (`def:constraints:descriptor-natural-spelling`).|
|`Nonsingleton`|A recognized nonsingleton operand (`def:constraints:descriptor-literal-reading`).|
|`AliasCycle`|A cyclic literal alias (`def:constraints:descriptor-static-types`).|
|`NaturalSpelling`|A `nat` magnitude that is empty or has a leading zero other than the single-byte zero (`def:constraints:descriptor-natural-spelling`), (`def:constraints:descriptor-well-formedness`).|
|`Identifier`|An identifier outside the ASCII reverse-domain syntax (`def:constraints:descriptor-static-types`).|
|`LocalIdSyntax`|A local ID outside `[a-z][a-z0-9-]*` (`def:constraints:descriptor-local-identifiers`).|
|`DuplicateId`|A repeated check or binding ID, or a repeated branch label within one binding (`def:constraints:descriptor-local-identifiers`).|
|`UnknownBinding`|Naming an undeclared binding, or an association binding where a branch binding is required (`def:constraints:descriptor-arm-bindings`).|
|`TypeName`|A `type-name` that names no resolved value type, or several generic instantiations (`def:constraints:descriptor-local-identifiers`).|
|`OperandSort`|Incompatible statically known operand sorts (`def:constraints:descriptor-static-types`).|
|`Width`|A width that is not positive (`def:constraints:descriptor-well-formedness`).|
|`BitIndex`|A `bytes-bit` index not less than `8 * width` (`def:constraints:descriptor-well-formedness`).|
|`SelectorMembers`|Repeated members in a byte-set selector (`def:constraints:descriptor-well-formedness`).|
|`Selector`|A selector that identifies no arm, an arm given two labels, or an unlabeled arm a selector could single out (`def:constraints:descriptor-arm-labels`).|
|`DependencyCycle`|A cycle between candidate checking and descriptor selection (`alg:constraints:descriptor-selection-order`).|

**Caveat (Open joins and gaps)** · `cav:constraints:guide-open-joins` `DescriptorPlan` is this change's private plan in `descriptor.rs`. The frozen declarations above join these providers; each join reads through once its provider is accepted, and none is settled by substituting an unadmitted callback (`rule:practice:development-order`).

- The context parameter and the leases: Unresolved: the account receiver form. Settles with (`sig:execution:account-capability-interface`) and (`listing:cbor:native-values-operations`).
- `PreparedContract`, `RootSelector`, `CheckedView` and `ContractIdentity`: Unresolved: the prepared contract, root selector, two-lifetime checked view and contract identity types. Settles with (`sig:cbor:foundation-root-interface`).
- `ValuePath`: Unresolved: the value path type. Settles with (`def:cbor:native-values-retained-context`).
- `SubjectOrigin`: Unresolved: the subject origin type. Settles with (`sig:composition:naming-reading`). A finding needs that origin to identify one supplied subject occurrence of the exact supplied set; if the declared-names form, which records its origin at document admission, cannot identify that occurrence, the missing item is the occurrence identity, a condition for the Constraints and Composition designs (`def:constraints:descriptor-truth-and-locations`), (`rule:composition:exact-supplied-subject-association`).
- `AdmittedConstraintRegistry`, including its value with no admitted entries: Unresolved: the supplied-extension registry type. Settles with (`sig:cbor:foundation-root-interface`) and (`dec:adapters:owners`). The supplier schema and operand-sort types an admitted call receives follow (`dec:constraints:descriptor-predicate-admission`) and (`dec:constraints:descriptor-grammar-admission`).
- `SuppliedAssociations`, including its empty value: Unresolved: the supplied-association type and its empty value. Settles with (`sig:composition:foundation-association-interface`) and (`rule:composition:exact-supplied-subject-association`).
- `RequiredCapability::edition` renders the explicit `uint` extension edition the descriptor writes (`def:constraints:descriptor-static-types`); matching it to an admission record: Unresolved: the width and identity of the admission edition. Settles with (`def:adapters:record`).
- `Ambiguous`, `Cancelled`, `SourceFailure` and `StorageFailure` in the foundation's outcome roster, beside this guide's design-fixed `Ambiguous` outcome and the `Unfinished` causes: Unresolved: the place of these four outcomes. Settles with (`def:transport:foundation-checked-outcomes`) and (`sig:execution:account-error-interface`).
- Gap: the internal seam through which complete-candidate selection evaluates a candidate arm's own `.pn` controls before a checked view of the whole root exists (`alg:constraints:descriptor-structural-order`). No guide or recorded handoff provides it; the Constraints and Foundation designs should.
- Gap: an account admission hook that reports a `pn-document` site, so that the codec's `AllocationPlan` can select a descriptor allocation; allocation admission takes no site and the recorder's points are the codec's (`sig:execution:account-recorder-interface`). The Accounting design should provide it, with the shared testing owner (`def:testing:shared-events`).

**Table (Provided consumers)** · `tab:constraints:guide-consumers` The provider is `pn-document` in every row; a consumer joins this section at its accepted revision, including the unresolved marks.

|Provided interface|Known consumer and use|
|------------------|----------------------|
|Literal edition, identifiers, capabilities and preparation refusal|Document construction, reading and generated adapters in `pn-document` and `pn-document-derive`; supplier admission later joins the same discovery list. Extraction runs in `pn-document` over the CDDL package's syntax access, so `pn-cddl-serde` imports nothing from `pn-document` and the package dependency direction holds (`impl:constraints:descriptor-ownership`), (`dec:cddl:typed-document-interface`).|
|Prepared descriptor, input-local checker, findings and stop semantics|Selected-root document checker, construction/reading and declared-document routes in `pn-document`; the independent test support and manual consumers select its public surface.|
|Association binding syntax and digest-only requirements reference|Exact supplied-set association facility; syntax discovery can precede its completed capability.|

## Identity, syntax and behavior · `sec:constraints:guide-behavior`

**Argument (Bound data)** · `arg:constraints:guide-bound-data` A `.pn` control attaches to exactly the selected shape and inserts no wrapper. Resolve a literal operand directly or through acyclic aliases, retaining the exact source and span; accept only the singleton data forms of (`def:constraints:descriptor-literal-reading`). One header selects one vocabulary edition before any operator dispatch. Preparation walks every reachable control and every branch of `or` and `when`, even when a runtime guard would skip it, because runtime values cannot authorize implementation of unknown syntax (`alg:constraints:descriptor-preparation`), (`dec:constraints:descriptor-cddl-carriage`).

**Argument (Typed plan)** · `arg:constraints:guide-typed-plan` Compile the literal array into tagged expression, binding, path, collection, comparator and grammar nodes rather than interpreting raw CDDL on each checked input. Keep exact natural magnitudes as normalized base-2^32 limbs, including `nat` values wider than a host integer. Resolve local IDs in separate check and binding tables, reject duplicates, invalid static sorts, cycles and bad known-token arity at preparation. Preserve unknown token identity as `Unsupported`; do not reinterpret a future token as an invalid instance. Infer a `type` target from the resolved rule and require an alias for multiple generic instantiations (`def:constraints:descriptor-natural-spelling`), (`def:constraints:descriptor-static-types`), (`def:constraints:descriptor-local-identifiers`).

**Argument (Input-local order)** · `arg:constraints:guide-input-order` Complete codec, backed extent and selected-root structural checks first. Establish branch bindings in descriptor order, then evaluate obligations in descriptor order. For nested controls, complete the inner control before its enclosing control and preserve siblings' retained order. Complete candidate contracts, including their controls, before calling selection unique; a failed candidate is not a successful alternative, while unsupported or unfinished candidates prevent a uniqueness claim. Reject a dependency from a candidate's own label back into its eligibility. An absent optional binding target records absence and supplies no label (`alg:constraints:descriptor-structural-order`), (`alg:constraints:descriptor-selection-order`), (`def:constraints:descriptor-arm-bindings`).

**Argument (Positions and scopes)** · `arg:constraints:guide-positions` A path starts at the current value, `root` restarts at the attached value, and `subject` selects only the supplied occurrence. Compare a wide index to backed cardinality before converting an in-range offset. Map keys compare as exact atomic typed keys; tag traversal opens the enclosed value without decoding tag-24 bytes. Preserve absence separately from null and empty. `each`, `some`, `some-over` and `for-type` use explicit continuation frames, retained member order and the defined depth-first occurrence order. `for-type` requires unique selection only at unions that can reach its named rule (`def:constraints:descriptor-paths`), (`def:constraints:descriptor-collections`), (`def:constraints:descriptor-occurrence-order`).

**Table (Evaluator work by source file)** · `tab:constraints:guide-recipe` These are exclusive `pn-document` implementation leaves. The package integration writer joins their module exports and shared prepared checker. The descriptor owner extracts `.pn` operands itself over the CDDL package's syntax access, so this change edits no `pn-cddl-serde` source (`impl:constraints:descriptor-reuse`), (`dec:cddl:typed-document-interface`).

|Path|Required representation and operation|
|----|-------------------------------------|
|`packages/document/src/evaluation/descriptor.rs`|Own `DescriptorPlan`, typed nodes, local ID tables, retained CDDL spans, `RequiredCapability`, binding and obligation order. Extract each `.pn` operand's singleton literal through the CDDL package's `decode_literal`, `ParsedCddl::node_span` and arena access, without a second lexer or parser; compile singleton literals iteratively, resolve capability evidence without invoking it, and reject static dependency cycles.|
|`packages/document/src/evaluation/constraints.rs`|Own explicit evaluation and diagnostic frames, path and collection cursors, scope/occurrence records, completed selection cache and finding construction; implement every built-in operator's truth and short-circuit order in (`tab:constraints:descriptor-scalar-operators`), (`tab:constraints:descriptor-logical-operators`) and (`tab:constraints:descriptor-relation-operators`). Do not hide unsupported association or supplier capabilities behind a successful local check.|
|`packages/document/src/evaluation/prefix.rs`|Own exact borrowed-magnitude decoding for `uint-be-min` and `u8-tagged-le-min`, minimality/framing and consumed-length result; distinguish truncated from complete nonminimal/trailing bytes before extent comparison, then pass the decoded claim to `pn_cbor_serde::extents::check_prefix` (`sig:cbor:account-extent-interface`), (`dec:cbor:account-extent-seam`).|
|`packages/document/src/{binding.rs,evaluation/prepared.rs,evaluation/borrowed.rs}`|The package integration writer joins existing sequence/predicate adapters and selected-root preparation to the single typed plan. The selected-root change writes its `borrowed.rs` edit in that change; the structural-selection edit, which replaces the old leading-unsigned-only selector, and then this change's edit each follow in that later change, in build order, applied by the package integration writer.|

**Argument (Operators and prefixes)** · `arg:constraints:guide-operators` Implement both byte orders without rewriting the retained byte field. A `bytes-bit` bit index is validated against `8 * width` at preparation. Compare exact natural magnitudes by limb sequence, bytes by octets, text by UTF-8 bytes, and tuple components in order; a kind or width mismatch is a reached operand failure. `unique` searches later index then earlier index; `set` ignores duplicate multiplicity; `zip-equal` checks actual cardinality before pair comparisons. The built-in prefix decoder consumes the entire field. `uint-be-min` zero is `00`, and `u8-tagged-le-min` uses one byte through `fc`, followed by the exact 2-, 4- or 8-byte little-endian widths after `fd`, `fe` or `ff`. A shorter or surplus complete spelling is nonconforming; missing required bytes are malformed (`def:constraints:descriptor-prefix-reading`), (`def:constraints:descriptor-comparators`).

**Argument (Extent and diagnosis)** · `arg:constraints:guide-extent-diagnosis` Evaluate a claim first, then establish actual backed members or octets. Greater claim is `Malformed`, smaller claim is completed nonconformance, equality holds; a prefix claim never authorizes claim-sized allocation. Earlier exhaustion stays `Unfinished`. A false relation carries the nearest check ID, source span and value positions; a terminal operand error under `not` or `or` remains terminal. Diagnostic descent follows (`alg:constraints:descriptor-diagnostic-descent`), and optional branch detail consumes its own admitted credit rather than asserting unvisited work. Retain the exact selected contract identity and subject origin (`cav:cbor:descriptor-extent-accounting`), (`def:constraints:descriptor-truth-and-locations`).

## Accounting and lifetime · `sec:constraints:guide-accounting`

**Argument (One account)** · `arg:constraints:guide-one-account` Preparation, input checking, repeated comparisons, failure construction and iterative disposal spend the caller's single cumulative account. Use the primitive composition of (`tab:constraints:descriptor-charge-composition`), including logical 1,024-octet blocks admitted before the first octet, the meter surcharge, widening naturals and actual allocation requests. A skipped predicate spends no runtime work but was still discovered at preparation. Failed candidates do not return their spent work. Resolver-call delta is zero for this local facility. Permits, the closing lease and the stop are the Accounting design's declarations (`sig:execution:account-capability-interface`); an immediate account call returns the borrowed `Stop`, which `Unfinished` carries (`sig:execution:account-error-interface`), (`dec:constraints:descriptor-shared-account`), (`alg:constraints:descriptor-charge-blocks`).

**Argument (Ownership and stop)** · `arg:constraints:guide-stop` Acquire the account permit and any prepaid close hold before inspecting or copying the associated content, then commit a charge once before action. Keep input bytes borrowed from the checked view; borrowed magnitude comparisons do not first allocate a host integer. A failed admission starts no next node or adapter; a supplier's understated cost is adapter contract violation, never predicate false or caller exhaustion. Host and source failure retain their distinct unfinished cause. Drop of a partially compiled plan or stopped evaluator walks its frames iteratively using held cleanup authority, without treating drop as a successful check. No asynchronous poll or cancellation scheduler is introduced at this boundary; a caller's cancellation can stop it as `Unfinished` (`alg:execution:account-before-action`), (`dec:execution:account-cleanup-reservation`), (`def:constraints:descriptor-charge-reading`).

## Assertions and focused controls · `sec:constraints:guide-evidence`

**Table (Trace and assertion routes)** · `tab:constraints:guide-trace` Each assertion belongs to its actual source/test owner, in debug and release where it guards a fixed executable definition. A broken control must remove or alter the stated premise and fail at the stated boundary; no test-only provider reinstalls missing evidence (`verif:constraints:descriptor-focused-controls`).

|Code region and governing statement|Assertion and valid neighbour|Deliberate broken control|
|-----------------------------------|-----------------------------|-------------------------|
|`descriptor.rs` literal compiler; (`def:constraints:descriptor-literal-reading`)|Assert exactly one extracted value, valid edition, unique IDs and acyclic aliases before publishing a plan; a direct and an aliased identical literal yield the same plan data while preserving distinct source identities.|A two-choice alias, duplicate ID or unknown token inside a false guard refuses preparation; an unsupported token reports `Unsupported`, not `InvalidContract`.|
|`constraints.rs` branch and scope frames; (`rule:cbor:unambiguous-structural-alternatives`)|Assert completed unique selection before exposing a label or occurrence; reordering disjoint arms preserves the selected label.|Two complete matches yield `Ambiguous`; one match plus an unfinished candidate cannot expose a label.|
|`prefix.rs` framing and extent; (`rule:cbor:selected-root-evaluation`)|Assert checked consumed length and actual backing before an extent-proportional request; equal `fd fd 00` decodes 253 and a content-backed equal extent holds.|`fd fc 00` is nonminimal, `fd` truncated, and a wide unbacked claim is malformed without a claim-sized request.|
|`constraints.rs` findings; (`inv:evidence:findings-stay-specific-to-their-evidence`)|Assert contract, check/binding ID, source span and relevant value positions in each reached failure; absent, null and empty remain distinct.|Negating a wrong-kind operand or placing it in `or` cannot convert it to false.|
|Account joins and supplier dispatch; (`rule:execution:no-calls-after-exhaustion`)|Assert exact-limit and one-short traces, zero resolver calls, retained close hold and an unbounded completed neighbour.|Inject one allocation refusal or underdeclared supplier charge; no later action starts and the cause remains distinct.|

**Table (Minimal path-to-case selection)** · `tab:constraints:guide-cases` The test owner places these cases under `packages/document/tests/descriptor_constraints.rs` and a descriptor leaf of the `pn-document` owner-local `test_support` module requested in (`alg:constraints:guide-shared-requests`); `Inspection` and `Site` below are that module's shapes, not the codec's. Fixture IDs below are required names for independently checked literals, not claims that rows already exist. The `Site` spellings are names requested of the `pn-document` test-support owner, with owner `pn-document`, operation `check-constraints` and the point shown, in that owner's lower-case hyphenated style; ordinal is one-based. Selecting a `pn-document` allocation site through the codec's `AllocationPlan` needs the account admission hook named as a gap in (`cav:constraints:guide-open-joins`). Inspection happens after the measured operation (`def:testing:shared-vector`), (`def:testing:shared-events`), (`sig:testing:shared-account`).

|Case and changed path|Input/expected ID and assertion|Support, fault and boundary|
|---------------------|-------------------------------|---------------------------|
|Literal/discovery, `descriptor.rs`|`descriptor/header-1` prepares required identifiers; `descriptor/unknown-guard` refuses unsupported in an unchosen arm.|Static `Vector` and `Inspection`; no supplier invocation; wrong-edition and cyclic-alias neighbours.|
|Prefixes/extent, `prefix.rs` and `constraints.rs`|`descriptor/prefix-transitions` uses (`ex:constraints:descriptor-prefix-vectors`); `descriptor/unbacked-wide` is malformed before a claim-sized allocation.|`AccountProbe`, `AllocationPlan` at `Site { owner: "pn-document", operation: "check-constraints", point: "claim-frames" }`, ordinal 1; sufficient and one-short allowance neighbours.|
|Section contract, `constraints.rs`|`descriptor/packet-valid` uses (`ex:constraints:descriptor-section-stack-hex`); `descriptor/packet-count-3` and `descriptor/packet-flag-0` retain the specified malformed and false findings.|Static byte vector and trace; compare owned and borrowed view, retain bytes and the first reached failure.|
|Combined contract, `constraints.rs`|`descriptor/record-valid`, both valid companions and each replacement in (`tab:constraints:descriptor-combined-refusals`).|Static expected bytes and `Inspection`; compare constructed, owned and borrowed paths, including absent versus present-empty.|
|Relations/selection, `constraints.rs`|`descriptor/relation-order-set-zip` covers strict/nonstrict, subset multiplicity, duplicate projection and unequal zip; `descriptor/overlap` exercises zero/one/two matches.|Actual selected-root candidate API; one unsupported candidate must block uniqueness.|
|Stop/supplier boundary, `descriptor.rs` and `constraints.rs`|`descriptor/supplier-discovery` finds unknown, absent-evidence and admitted identities; `descriptor/understated` stops with adapter violation.|Admitted reviewed supplier only when its evidence exists; `AccountProbe` observes zero resolver calls. A mock proves its supplied condition only.|

**Procedure (Verification selection)** · `alg:constraints:guide-verification` With the accepted provider interfaces, the `pn-document` `test-support` feature and the real target present, run `cargo +nightly test -p pn-document --features derive,naming,test-support --test descriptor_constraints --offline --locked --profile gate` and the same selection with `--release` in place of `--profile gate`, which narrow the Document rows of (`tab:testing:shared-support-commands`) to this target. Run the existing `pn-document` Clippy selections of the operative entry, the default, `naming`, `hash-protocol` and `derive` selections, each with `--all-targets --no-deps --offline --locked --profile gate -- -D warnings`; an all-features selection does not replace them (`dec:testing:shared-features`). Run the repository's documentation/format and source checks through the operative entry, which remains `ci/check.sh` until the measured entry's accepted cutover. Under that entry the `test-document-declarations` gate row selects every `pn-document` test target, while its release row selects only `--test declarations`; the entry owner adds `--test descriptor_constraints` to that release selection with the target. A nonexistent target is not a passing selection. The codec's existing development dependency enables the codec's own `test-support` recorder; `pn-document`'s requested `test-support` feature enables the owner-local support. A small-stack deep descriptor and input must exercise preparation, evaluation, diagnosis and disposal, and actual supplier admission needs its independent cost/backing evidence. Miri and real supplier evidence remain separate gates where the owning design requires them; a local mock cannot close them (`verif:constraints:descriptor-focused-controls`), (`rule:testing:independent-expectations`).

## Integration requests · `sec:constraints:guide-integration`

**Procedure (Package and syntax joins)** · `alg:constraints:guide-package-requests` The `pn-document` package integration owner adds `pub mod constraints;`, `mod descriptor;` and `mod prefix;` to `packages/document/src/evaluation/mod.rs`, so that the `pn_document::evaluation::constraints` path carries only the declarations of (`sig:constraints:guide-prepared-interface`). In `packages/document/src/evaluation/prepared.rs`, recognize `.pn`, invoke the single typed compiler after source resolution, attach plans to each reachable control and retain the complete required-capabilities list; in `binding.rs`, route existing sequence/predicate descriptions through that plan. This change's `borrowed.rs` edit follows the selected-root and structural-selection edits in build order and is applied in this change by the package integration writer: join `borrowed.rs` to the selected-root and complete candidate interfaces, and retain the original checked bytes and source spans. The descriptor owner extracts singleton literal operands in `descriptor.rs` through the CDDL package's `decode_literal`, `ParsedCddl::node_span` and arena access; this change requests no `pn-cddl-serde` edit, and alias resolution inside an operand is unresolved as stated in (`tab:constraints:guide-imports`) (`dec:cddl:typed-document-interface`). The exact supplied-set association facility joins its operand evaluation at the `subjects` and `subject` operand dispatch in `constraints.rs`; the writer of these leaves owns that hook, which reports those operands `Unsupported` until that facility's accepted interface exists. No shared source edit is made by this guide (`impl:constraints:descriptor-reuse`), (`def:constraints:descriptor-subject-operands`).

**Procedure (Manifest, index and gate joins)** · `alg:constraints:guide-shared-requests` The `pn-document` package integrator retains the existing `pn-cbor-serde` `serde`, `value` and `alloc` dependency features and the existing development `test-support` feature; add only accepted new edges to `packages/document/Cargo.toml` and its lock after provider signatures and actual source exist. Add `pn-transport-test-fixtures` as a development-only dependency when its admitted package exists; no production dependency on it is allowed. The same integrator adds a non-default `test-support` feature to `packages/document/Cargo.toml` that forwards `pn-cbor-serde/test-support` through the existing dependency, once the `pn-document` test-support owner's module exists; that owner creates `packages/document/src/test_support/mod.rs` with the owner-local shapes of (`def:testing:shared-events`) and (`def:testing:shared-inspection`), and the descriptor leaf joins it. Other `pn-document` changes request the same feature and module, so one writer creates them and later leaves join that root rather than adding a second support module (`dec:testing:shared-features`), (`cav:transport:foundation-testing-handoff`). The shared test-support owner adds rows for the named vectors and the actual `packages/document/tests/descriptor_constraints.rs` target to `docs/testing.md` only with the implementation commit that makes them real. The verification owner adds an existing-target consumer selection if public descriptor use needs a detached witness; the root integration owner updates `.linter/owners.toml` and the measured entry's package/target selection only after the actual paths exist. The design/status owner records code and evidence by commit ID under (`tab:transport:implementation-gaps`), without converting this guide's planned cases into passing status (`rule:testing:shared-file-owner`), (`def:practice:document-stages`).

**Argument (Compatibility and acts)** · `arg:constraints:guide-compatibility` The descriptor extends the selected contract's accepted set; it does not alter instance bytes, normalized source, a consumer's schema or an old identifier's meaning. Preserve an incoming contract's exact UTF-8 text for its name even when an equivalent literal array would decode identically. The `.pn` spelling remains provisional outside this library until an authorized registration; no guide action registers it. The edition-one association reference is digest-only; callers with a tuple form must adapt their contract rather than receive a permissive fallback. New supplier implementation, public identifier allocation and registry admission each require their own owner and evidence (`def:constraints:descriptor-source-binding`), (`dec:constraints:descriptor-meaning-per-identity`), (`open:constraints:descriptor-public-registration`).

## Open conditions and examination · `sec:constraints:guide-open`

**Open Question (Selected root against the prepared contract)** · `open:constraints:guide-selected-root` The design passes both `exact_contract` and `selected_root` to preparation, and a prepared contract already retains its root selection (`sig:constraints:descriptor-preparation-interface`), (`sig:cbor:foundation-root-interface`), (`def:constraints:descriptor-singleton-carrier`). The proposed `InvalidDescriptorReason::SelectedRoot` decides a question the design leaves open. The Constraints design decides: when `selected_root` names a root other than the one `exact_contract` retains, does `prepare_descriptor` refuse as `InvalidContract`, refuse under another class, or prepare the descriptor for the named root? Until it answers, the variant stays proposed and the other declarations stay frozen.

**Open Question (Provider joins)** · `open:constraints:guide-provider-joins` Each provider join of the frozen declarations is listed in (`cav:constraints:guide-open-joins`) as an unresolved join followed by the cited label it settles with, together with the two gaps no guide provides. A changed semantic contract returns to its design rather than being decided by this guide (`sig:constraints:descriptor-preparation-interface`).

**Open Question (Admitted suppliers and associations)** · `open:constraints:guide-supplier-joins` The registry, `ConstraintEvaluator`, prefix decoder and evidence signatures follow the registry type joined in (`cav:constraints:guide-open-joins`); actual supplier qualification remains open under (`open:constraints:descriptor-supplier-admission`). Association operands complete only once the supplied-association and subject-origin joins read through; until then discovery is available and the capability reports unsupported. Public `.pn` registration remains with the authorized registry under (`open:constraints:descriptor-public-registration`). Neither boundary blocks input-local built-ins from being specified. Calling or testing them through these signatures still needs a registry value with no admitted entries and an empty supplied-association value, which follow their types.

**Open Question (Primitive sequences)** · `open:constraints:guide-primitive-sequences` The design requires this guide to fix each supported operation's primitive sequence, including byte-to-magnitude conversion, and the element layout and growth policy on which allocation-request totals depend (`cav:constraints:descriptor-schedule-agreement`). This revision fixes the charge families of (`tab:constraints:descriptor-charge-composition`) but not those per-operator sequences, and the account's own head, payload, extent and counter-growth sequences remain open. Unresolved: the per-operation primitive sequences. Settles with (`open:execution:account-operation-sequences`) and (`open:execution:allowance-guide-sequences`). Until the Accounting design settles those and a revision of this guide, examined like this one, adds the descriptor sequences, two builders can report different work or allocation-request totals for the same descriptor operation. The exact-limit and one-short cases therefore take their limit from the recorded unbounded trace of the same build, and no charge vector beyond the structural events is a fixed expected value; this condition blocks code acceptance of the account-dependent paths, not the input-local semantics (`dec:constraints:descriptor-shared-account`).

**Caveat (Further evidence)** · `cav:constraints:guide-evidence-limits` The focused controls are requirements for a later code change, not results of this guide's checks. The required complete operator, prefix, stop and cleanup paths remain in scope; only the scenarios below are deferred, each in the risk form of (`def:testing:deferred-test`). The design/status owner records them in the existing completion record when the descriptor code lands, because that record is a shared file (`rule:practice:completion-record`), (`cav:constraints:descriptor-evidence-scope`).

|Deferred scenario and test form|Risk, present evidence and limit|Why outside the floor; trigger and owner|
|-------------------------------|--------------------------------|----------------------------------------|
|`pn-document` descriptor evaluator: seeded generated descriptors nesting `or`, `when`, `not`, quantifiers and relations beyond the listed operator rows, judged by an independent reference evaluator in test code.|At risk are (`alg:constraints:descriptor-diagnostic-descent`) and (`rule:cbor:bound-constraint-extensions`): an untested nesting could reorder a short circuit, lose the first decisive failure or turn a terminal operand error into false. Present evidence is each operator's focused row, a terminal error under `not` and `or`, and both worked contracts; it covers only the listed nestings.|Each operator's truth and order is already fixed by a focused row, and the combination space is open-ended. Trigger: a failing focused nested-logic path, or a new operator or edition. Owner: the `pn-document` package owner.|
|`pn-document` relations: `unique`, `set`, `zip-equal` and `some-over` over large and index-width-adjacent cardinalities, with recorded account traces.|At risk are (`cav:constraints:descriptor-relation-traversal`) and (`rule:execution:counted-library-work`): an accelerated search could select a different witness or charge, or a hidden finite cap could appear. Present evidence is the small-collection relation table and the deep-input iteration case; neither reaches large cardinalities.|The design defers collection-size combinations until a concrete risk warrants them. Trigger: an index-accelerated search or a performance campaign. Owner: the `pn-document` package owner.|
|Admitted suppliers: descriptors combining several admitted predicates and supplied grammars with mixed incremental and atomic costs.|At risk is (`dec:constraints:descriptor-predicate-admission`): a cost or stop interaction between suppliers could misattribute an adapter violation or start work after a latch. Present evidence is one supplier of each kind in the stop/supplier case, available only once an admitted supplier exists.|No admitted supplier exists yet. Trigger: the second admitted supplier. Owner: the extension-admission owner.|

**Procedure (Separate examinations)** · `alg:constraints:guide-examination` Independent guide examination checks this design trace and every accepted provider join before guide publication under (`rule:practice:commit-writer`) and (`gate:practice:commit-publication`). A later code examination checks actual source, focused controls, supplier evidence and selected commands on its combined tree; the status entry records that commit and its evidence separately. The final whole-tree verification must include the descriptor route when it exists. Guide acceptance alone is neither a code result nor a readiness notice (`rule:practice:development-order`).

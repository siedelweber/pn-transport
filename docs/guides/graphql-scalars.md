# Standard scalar and introspection contracts · `guide:graphql:scalar-forms`

## Identity and finished boundary · `sec:graphql:scalar-guide-boundary`

This guide specifies the standard scalar and fixed introspection change in `pn-graphql-cbor`, as designed by (`spec:graphql:scalar-forms-design`). Its declarations and fixtures are requirements for code to be written; the implementation status belongs to (`tab:transport:implementation-gaps`). It uses the native value, selected-root, CDDL document and SDL printer facilities, and it supplies no resolver, schema registry, second CDDL checker, SDL lexer or view-selection middleware (`dec:graphql:scalar-forms-home`), (`dec:graphql:scalar-forms-delivery`).

The supported scalar roster is the five fixed built-ins, six explicitly registered rich scalars and eight fixed introspection types at descriptor edition `[0, 0, 0]`. The introspection language edition is October 2021 and the selected default printer edition is `pn_sdl_serde::serde::PrinterEdition::V0`. Before the stable release these identities carry no compatibility promise, and every library-assigned edition and form version is zero (`def:graphql:scalar-forms-identities`), (`dec:graphql:scalar-forms-introspection-edition`), (`dec:transport:stable-identities`). The document-leaf sources use the provisional tag numbers specified in (`open:graphql:scalar-forms-leaf-allocation`); publication of those three identities waits for their public allocation, while their adapters and controls use the provisional forms.

## Interface contract · `sec:graphql:scalar-guide-interface`

**Decision (Declaration status)** · `dec:graphql:scalar-guide-status` The module paths, descriptor discriminators, operation names, built-in result categories, fixed tables, and failure distinctions below are **frozen** renderings of (`def:graphql:scalar-forms-descriptor`), (`sig:graphql:scalar-forms-operations`) and (`dec:graphql:scalar-forms-delivery`), with guide-owned Rust spellings fixed by this guide. A signature marked **partial freeze** freezes its name, parameter roles and order, and result class; its named provider type remains unresolved. No declaration here is proposed as a change of scalar meaning. A declaration owed by a provider guide that is not yet on `main` is consumed as an unresolved join, not redeclared (`dec:transport:component-guide-boundary`), (`def:practice:document-stages`).

**Signature (Modules and fixed descriptors)** · `sig:graphql:scalar-guide-descriptors` `pn_graphql_cbor::scalars` is a public module without a feature gate; its `descriptors`, `coercion`, `contracts` and `introspection` children are public. `ScalarDescriptor` is read-only and has no public field or constructor: the built-in and introspection lookup constructors admit only the fixed roster, while a rich descriptor is constructed only from a successfully prepared library contract. `ScalarKind` is the complete scalar roster, and `FixedType` is the introspection roster. `DescriptorIdentity` carries the complete fixed identifier and edition, never an inferred GraphQL-name match. `ScalarDescriptor::contract` is `None` only for a fixed built-in or introspection type; a custom scalar cannot acquire the fixed-form exception by omitting a URL (`tab:graphql:scalar-forms-identities`), (`rule:graphql:wire-type-contract-carrier-coverage`).

**Listing (Descriptor surface)** · `listing:graphql:scalar-guide-descriptors`

```rust
// pn_graphql_cbor::scalars::descriptors; no feature gate
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScalarKind {
    Int, Float, String, Boolean, ID,
    Bytes, BigInt, Decimal, InsertedDocument, DocumentReference, Document,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixedType {
    Schema, Type, TypeKind, Field, InputValue, EnumValue, Directive, DirectiveLocation,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DescriptorIdentity {
    pub identifier: &'static str,
    pub edition: [u32; 3],
}
#[derive(Debug)]
pub struct ScalarDescriptor<'contract, 'support, 'account> {
    kind: ScalarKind,
    graphql_name: &'contract str,
    contract: Option<&'contract crate::scalars::contracts::ScalarContract<'support, 'account>>,
}
impl<'contract, 'support, 'account> ScalarDescriptor<'contract, 'support, 'account> {
    pub fn kind(&self) -> ScalarKind;
    pub fn name(&self) -> &str;
    pub fn identity(&self) -> DescriptorIdentity;
    pub fn description(&self) -> &'static str;
    pub fn contract(&self) -> Option<&'contract crate::scalars::contracts::ScalarContract<'support, 'account>>;
    pub fn specified_by_url(&self) -> Option<&str>;
}
pub fn builtin<'contract, 'support, 'account>(
    kind: ScalarKind,
) -> Option<ScalarDescriptor<'contract, 'support, 'account>>;
pub fn fixed_type(kind: FixedType) -> DescriptorIdentity;
// Name may be changed by explicit registration; the pinned contract cannot.
pub fn rich<'contract, 'support, 'account>(
    kind: ScalarKind,
    graphql_name: &'contract str,
    contract: &'contract crate::scalars::contracts::ScalarContract<'support, 'account>,
) -> Result<ScalarDescriptor<'contract, 'support, 'account>, DescriptorFailure>;
#[derive(Debug)]
pub enum DescriptorFailure {
    NotRichScalar,
    WrongContract,
}
```

`builtin` returns `None` for a rich kind. Its descriptor has no contract, so the caller chooses its lifetimes, and no variance of the account types is assumed. `rich` refuses a built-in kind and a contract prepared for another kind. It compares only those two fixed discriminators and reads no name text, so it needs no lane. It judges neither a name nor a duplicate: a fixed-name replacement and an incompatible duplicate are refused by the later registration step, which belongs, with its duplicate-set judgment, to the served-view facility that consumes this descriptor and keeps the same refusal distinction. That step searches the fixed identities before registrations under its own charged lookup (`dec:graphql:scalar-forms-registration`), (`dec:graphql:scalar-forms-lowering`), (`def:graphql:schema-lookup-operands`). The `graphql_name` borrow belongs to the caller on success and remains with the caller on failure; the descriptor borrows its checked contract and its support/account bindings, and does not close it. `DescriptorFailure` performs no account action.

**Signature (Contract and carrier join)** · `sig:graphql:scalar-guide-contracts` `ScalarContract<'support, 'account>` is a retained result that outlives its preparation call. Its source is static, and its admitted extension/naming support is borrowed for `'support`. Its own URL text reservation borrows the enclosing account for `'account`, independently of the shorter lane-handle borrow. The document and query carriers it retains keep their providers' owned closing authority, because a carrier's complete output is a native `SegmentedOutput` and a returned CDDL model requires owned closing (`dec:execution:account-retained-binding`), (`sig:execution:account-retained-return-interface`), (`dec:cddl:syntax-account-binding`), (`sig:documents:admission-contract-operations`). Preparation therefore requires an owned-backed selected lane. On a borrowed-only lane, `prepare_standard` returns `Unsupported` with capability `owned-closing` before admission or acquisition, without charge or latch, unless the lane is already stopped (`dec:execution:account-owned-closing`). A caller supplies admitted contract/extension support and explicit immutable naming support, and preparation uses the selected lane and retains the support binding with the prepared descriptor (`dec:graphql:scalar-forms-preparation`), (`dec:composition:naming-support`). `pn_document::Support` is rendered by the declared-names guide (`sig:composition:declared-names-declarations`); this guide declares no support or hash admission. `close` settles only the original finite reservations at their checkpoints and returns the owner if settlement is pending or fails; `close_failure` borrows its retained cause. Drop may dispose only with prepaid authority and never certifies logical settlement. On preparation refusal, every acquired payload and closing obligation stays in the returned partial owner until its finite close; failed close returns that owner with its cause (`dec:execution:account-retained-finish`), (`dec:execution:account-release-signals`). The constructor and carrier shape are a **partial freeze** because the checked source, query and prepared description come from the contract-documents guide. Unresolved: the exact CDDL/query constructors and checked contract handle used by `prepare_standard`. Settles with (`sig:documents:admission-contract-operations`) and (`dec:documents:admission-contract-layers`). That guide declares `pn_envelope::{CddlDocumentV0, CddlQueryV0}` and `pn_document::contracts::CheckedContract`; this guide declares none of them. Unresolved: qualification of the common-account CDDL syntax provider used while preparing the source. Settles with (`open:cddl:concrete-account-binding`). Its selected-lane binding is fixed by (`dec:cddl:syntax-account-binding`).

The selected descriptor of a standard rich scalar is its fixed rich identity, and `kind` names exactly one such identity through its suffix (`tab:graphql:scalar-forms-sources`), (`dec:graphql:scalar-forms-registration`). The GraphQL name enters neither preparation nor the pinned contract. `prepare_standard` therefore takes that `kind`, the two supports and the selected lane, and returns the retained preparation. `rich` then attaches the caller's GraphQL name to form the prepared descriptor, which borrows that retained preparation for the literal, native and completed-value operations (`dec:graphql:scalar-forms-preparation`). This construction order is frozen.

The contract's retained authorities form a fixed set, not a growing holder. The URL text reservation is requested once for the complete URL before its octets are written and is kept in fixed control state. The document carrier, the query carrier and the checked contract each keep their own authority under their provider's close. The contract therefore makes no holder append. Its close follows the retained-result checkpoint of (`dec:graphql:schema-close`), and a pending or failed close keeps every remaining authority in the returned owner (`dec:execution:account-retained-binding`), (`dec:execution:account-retained-finish`). Unresolved: the owner of the prepared description. The contract-documents guide renders `CheckedContract<'source, 'description, 'account>` borrowing a caller-held `PreparedTheory`. This type's two lifetime parameters instead assume the owning preparation result of the document owner; with the borrowed form alone, this type would also carry a description lifetime. Settles with (`dec:documents:admission-contract-layers`).

**Listing (Contract surface)** · `listing:graphql:scalar-guide-contracts`

```rust
// pn_graphql_cbor::scalars::contracts; no feature gate
use pn_cbor_serde::account::{Lane, OperationFailure, Stop};
use pn_document::evaluation::AdmittedRegistry;
use pn_document::Support;
use crate::scalars::descriptors::ScalarKind;

#[derive(Debug)]
pub struct ScalarContract<'support, 'account> {
    kind: ScalarKind,
    source: &'static [u8],
    url: String,
    extensions: &'support AdmittedRegistry,
    support: &'support Support<'support>,
    // URL text authority: its RetainedReservation<'account>, kept as its
    // ClosingLease<'account> after a pending or failed close
    // document carrier, query carrier and checked contract with its
    // prepared description: provider join, each closing its own authority
}
impl ScalarContract<'_, '_> {
    pub fn source(&self) -> &'static [u8];
    pub fn specified_by_url(&self) -> &str;
    pub fn kind(&self) -> ScalarKind;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'_>>;
}
#[derive(Debug)]
pub enum ContractFailure<'support, 'account> {
    NotRichScalar,
    Unsupported { capability: &'static str, partial: ContractPartial<'support, 'account> },
    Stopped { stop: Stop<'account>, partial: ContractPartial<'support, 'account> },
    Operation { cause: OperationFailure, partial: ContractPartial<'support, 'account> },
}
#[derive(Debug)]
pub struct ContractPartial<'support, 'account> {
    extensions: &'support AdmittedRegistry,
    support: &'support Support<'support>,
    // URL text authority, carriers and checked contract acquired so far,
    // each with its original authority: provider join
}
impl ContractPartial<'_, '_> {
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'_>>;
}
pub fn prepare_standard<'support, 'account>(
    kind: ScalarKind,
    extensions: &'support AdmittedRegistry,
    support: &'support Support<'support>,
    lane: &Lane<'account>,
) -> Result<ScalarContract<'support, 'account>, ContractFailure<'support, 'account>>;
```

A supplied prepared descriptor uses the prepared-input route: charge its entry, compare descriptor identity, exact contract/root and immutable support binding in that order using the document owner's comparisons, then charge indexed access and exit before scalar work. This route acquires no second contract or definition charge. Ordinary preparation pays the full document-owner trace per occurrence, including fixed sources (`dec:graphql:scalar-forms-preparation`), (`dec:execution:account-logical-reuse`), (`dec:graphql:scalar-forms-fixed-material`). The four operations below receive their descriptor as an already checked coordinate and pay its direct-access trace (`dec:graphql:scalar-forms-logical-sequences`); their signatures carry no requested identity, contract/root or support operand, so none of them performs these three comparisons. Gap: the Scalars design orders the comparisons but does not name the operands that an operation receiving only the supplied descriptor compares it with. Until it does, the prepared-input route has no rendered entry, and its controls cannot be written.

A failing fixed source, digest, document or URL relationship is a library-definition assertion in both debug and release, never a caller malformed-input error or a returned `ContractFailure` (`rule:practice:compiled-definitions`), (`just:practice:definition-fault`).

**Signature (Scalar value and failures)** · `sig:graphql:scalar-guide-coercion` Every productive operation takes the selected `&Lane<'_>` and retains descriptor identity and source path on success (`sig:graphql:scalar-forms-operations`), (`dec:execution:account-shared-borrow`). A borrowed native view stays borrowed; a conversion owns a `NativeValue` with its original prepaid close, whose owned provider remains qualified by (`open:execution:account-owned-promotion`). `coerce_literal` takes the parsed executable and its `ValueId`, which together render the design's constant role and preserve its exact span and backed lexeme; `coerce_variable` and `check_completed` take native views. `adapt_result` has typed alternatives and an explicit native-view route; it never guesses a conversion from text or an integral float. The result is a separate successful token with private fields, never an unexamined `ValueView` promoted by a caller. The operations are crate-visible to rules, exchange and Records facilities (`dec:graphql:scalar-forms-directions`), (`dec:graphql:scalar-forms-results`).

**Listing (Scalar operations)** · `listing:graphql:scalar-guide-operations`

```rust
// pn_graphql_cbor::scalars::coercion; no feature gate
use pn_cbor_serde::account::{Lane, OperationFailure, OwnedClosingLease, Stop};
use pn_cbor_serde::value::native::{CodecFailure, FloatBits, NativeBuilder, NativeValue, Scalar, ValuePath, ValueView};
use pn_cbor_serde::profile::typing::CodecTyping;
use pn_document::evaluation::CheckFailure;
use crate::rules::ast::{ParsedExecutable, SourceSpan, ValueId};
use crate::scalars::descriptors::{DescriptorIdentity, ScalarDescriptor};

#[derive(Debug)]
pub enum ScalarValue<'value> {
    Borrowed(ValueView<'value>),
    Converted { source: ValueView<'value>, output: NativeValue },
    Literal { at: SourceSpan, output: NativeValue },
    Typed { source_path: &'value ValuePath, output: NativeValue },
}
#[derive(Debug)]
pub struct AdmittedScalar<'value> {
    descriptor: DescriptorIdentity,
    value: ScalarValue<'value>,
}
#[derive(Debug)]
pub enum ScalarOrigin<'a> { Literal(SourceSpan), Native(&'a ValuePath) }
impl<'value> AdmittedScalar<'value> {
    pub fn descriptor(&self) -> DescriptorIdentity;
    pub fn origin(&self) -> ScalarOrigin<'_>;
    pub fn value(&self) -> &ScalarValue<'value>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'_>>;
}
#[derive(Debug)]
pub enum TypedScalarValue<'value> {
    Int(i32), Float(FloatBits), Text(&'value str), Boolean(bool),
    IdInteger(Scalar), Native(ValueView<'value>),
}
#[derive(Debug)]
pub struct TypedScalarResult<'value> {
    pub source_path: &'value ValuePath,
    pub value: TypedScalarValue<'value>,
}
#[derive(Debug)]
pub enum ResultOrigin<'value> {
    Typed(&'value ValuePath),
    Native(ValueView<'value>),
}
#[derive(Debug)]
pub enum ScalarFailure<'value, 'contract, 'account> {
    LiteralMismatch { at: SourceSpan },
    VariableMismatch { source: ValueView<'value> },
    ResultMismatch { source: ResultOrigin<'value> },
    CompletedMismatch { source: ValueView<'value> },
    Unsupported { capability: &'static str, source: Option<ResultOrigin<'value>>, partial: ScalarPartial },
    Stopped { stop: Stop<'account>, partial: ScalarPartial },
    Operation { cause: OperationFailure, partial: ScalarPartial },
    Codec { cause: CodecFailure, partial: ScalarPartial },
    Contract { cause: CheckFailure<'contract, 'static, 'account>, partial: ScalarPartial },
}
#[derive(Debug)]
pub struct ScalarPartial {
    builder: Option<NativeBuilder>,
    output: Option<NativeValue>,
    text: Option<(String, OwnedClosingLease)>,
    typing: Option<CodecTyping>,
}
impl ScalarPartial {
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'_>>;
}
pub(crate) fn coerce_literal<'value, 'contract, 'account>(
    descriptor: &ScalarDescriptor<'contract, '_, 'account>,
    document: &ParsedExecutable<'_, '_>,
    constant: ValueId,
    lane: &Lane<'account>,
) -> Result<AdmittedScalar<'value>, ScalarFailure<'value, 'contract, 'account>>;
pub(crate) fn coerce_variable<'value, 'contract, 'account>(
    descriptor: &ScalarDescriptor<'contract, '_, 'account>,
    value: ValueView<'value>,
    lane: &Lane<'account>,
) -> Result<AdmittedScalar<'value>, ScalarFailure<'value, 'contract, 'account>>;
pub(crate) fn adapt_result<'value, 'contract, 'account>(
    descriptor: &ScalarDescriptor<'contract, '_, 'account>,
    typed_result: TypedScalarResult<'value>,
    lane: &Lane<'account>,
) -> Result<AdmittedScalar<'value>, ScalarFailure<'value, 'contract, 'account>>;
pub(crate) fn check_completed<'value, 'contract, 'account>(
    descriptor: &ScalarDescriptor<'contract, '_, 'account>,
    value: ValueView<'value>,
    lane: &Lane<'account>,
) -> Result<AdmittedScalar<'value>, ScalarFailure<'value, 'contract, 'account>>;
```

`coerce_literal` returns an owned value; its success lifetime has no borrowed native value and may be shortened freely. Its literal origin is the parser's `SourceSpan`, including its `SourceId`, and a literal mismatch preserves that span. A converted native input retains its source `ValueView` beside the owned result, so the path remains available without constructing another codec path. A native mismatch returns the source view; a typed result without a native source carries its caller's borrowed path. On failure the parser and descriptor remain with their callers. A partial builder or converted output remains in `ScalarPartial`; `close` uses its original authority, and failure returns that owner for later settlement. An `AdmittedScalar` with converted output similarly closes its native owner, returns itself on failed settlement and exposes the retained cause; the borrowed-view route has no new native reservation. Drop may use only prepaid finite disposal and does not certify logical close. A returned `CodecFailure` or `CheckFailure` must retain its provider's partial owner and closing cause; the provider signatures do not render that transfer, so those variants are partial freezes rather than a claim that dropping a borrowed close authority settles it (`dec:execution:account-retained-binding`), (`dec:execution:account-release-signals`), (`sig:execution:account-retained-return-interface`). Mismatch is semantic; an account stop, host failure or unsupported evaluator capability is operational or unfinished. Input mismatch maps to a located request error, result mismatch to field completion and null propagation, and completed-answer mismatch to a Records finding (`dec:graphql:scalar-forms-account`), (`rule:graphql:graphql-error-distinctions`).

The three `ScalarValue` routes that own a `NativeValue` use the native guide's owned return form, while `ScalarContract<'support, 'account>` borrows the account for its own URL reservation and retains its carriers' owned closing. These are owner choices fixed by (`dec:execution:account-retained-binding`). An owned conversion selects an owned-backed lane before acquisition; a borrowed-only lane returns `OwnerRequired` as Unsupported before admission, without charge or latch, unless it is already stopped (`dec:execution:account-owned-closing`). The owned return awaits the selected fallible `Rc` owner provider and toolchain qualification named by (`dec:execution:account-owned-provider`), (`open:execution:account-owned-promotion`). Standard preparation awaits it too, because its retained carriers need owned closing; so do every rich descriptor and every literal coercion, whose result always owns its output. Only the borrowed-view routes for built-in kinds, which convert nothing, need no owner promotion. The native value's flat-store disposal follows its native owner, while the separate resident codec holder and value-disposal trace follows the codec owner; this scalar layer adds neither a second holder nor a second disposal pass (`alg:cbor:native-values-copy-drop`), (`dec:execution:account-retained-holder`), (`dec:execution:account-value-disposal`). BigInt and Decimal read their exact parts through `ValueView::big_integer` and `ValueView::decimal`, passing the `CodecTyping` that `CheckedView::codec_typing` returns for the checked value and that typing's root route as the selected-type evidence (`sig:cbor:native-guide-exact-accessors`), (`listing:cbor:selected-root-guide-check`), (`def:cbor:native-values-exact-numbers`). The typing retains owned closing authority, so these routes also need an owned-backed lane; it closes at the operation's temporary checkpoint, and a failed close keeps it in `ScalarPartial` (`sig:cbor:deterministic-codecs-operations`). The native-values guide supplies value and path types and their native close; the deterministic-codecs guide supplies `pn_cbor_serde::profile::typing::CodecTyping`, which stays with the codec (`sig:cbor:native-guide-handles`), (`sig:cbor:deterministic-codecs-typing`).

**Signature (Introspection descriptors)** · `sig:graphql:scalar-guide-introspection` The introspection module supplies immutable descriptor data for validation and answer interpretation. `FieldShape`, `ArgumentShape`, `TypeShape` and `DirectiveShape` are `#[non_exhaustive]`, so a caller reads their public fields but cannot construct one; the indexed inventories are deterministic and carry declaration order, while operation response order is determined later by collected selections. The module does not take a served view, resolve `__type`, invoke a field or decide a middleware policy (`dec:graphql:scalar-forms-introspection-edition`), (`dec:graphql:scalar-forms-view`).

**Listing (Introspection data)** · `listing:graphql:scalar-guide-introspection`

```rust
// pn_graphql_cbor::scalars::introspection; no feature gate
use crate::scalars::descriptors::{DescriptorIdentity, FixedType};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeKind { Scalar, Object, Interface, Union, Enum, InputObject, List, NonNull }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct FieldShape {
    pub name: &'static str,
    pub result_type: &'static str,
    pub arguments: &'static [ArgumentShape],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ArgumentShape {
    pub name: &'static str,
    pub input_type: &'static str,
    pub default_text: Option<&'static str>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct TypeShape {
    pub name: &'static str,
    pub identity: DescriptorIdentity,
    pub description: &'static str,
    pub fields: &'static [FieldShape],
    pub enum_members: &'static [&'static str],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DirectiveShape {
    pub name: &'static str,
    pub arguments: &'static [ArgumentShape],
    pub locations: &'static [&'static str],
    pub repeatable: bool,
}
pub fn fixed_shape(kind: FixedType) -> &'static TypeShape;
pub fn standard_directives() -> &'static [DirectiveShape];
pub fn meta_fields() -> &'static [FieldShape];
pub fn type_kind_members() -> &'static [&'static str];
pub fn directive_location_members() -> &'static [&'static str];
```

These are complete read-only lookup signatures; returned slices are static and require no close. `TypeShape` describes only fixed vocabulary. A served-view projector supplies custom type, field, deprecation and default data and keeps its checked-view lifetime; this module does not fabricate a full-profile registry (`dec:graphql:scalar-forms-view`), (`dec:execution:engine-discovery`).

**Table (Declaration statuses)** · `tab:graphql:scalar-guide-statuses` Each row assigns one status to every declaration in the listings; a partial freeze retains the listed name, parameter roles and order, and result class while the cited provider closes its type. No status row grants a caller a constructor for a private field (`dec:graphql:scalar-guide-status`).

|Declarations|Status and remaining join|
|------------|-------------------------|
|`ScalarKind`, `FixedType`, `DescriptorIdentity`, `DescriptorFailure`, `builtin`, `fixed_type` and their accessors|Frozen fixed identity and lookup contract (`def:graphql:scalar-forms-descriptor`).|
|`ScalarDescriptor`, `rich` and their accessors|Frozen construction order and borrow of the retained preparation (`dec:graphql:scalar-forms-preparation`), (`dec:execution:account-retained-binding`); the borrowed `ScalarContract` keeps its own row's partial freeze.|
|`ScalarContract<'support, 'account>`, `ContractPartial<'support, 'account>`, `ContractFailure<'support, 'account>`, `prepare_standard` and their accessors|Partial freeze for the contained carrier and checked-contract types, the prepared-description owner and the exact partial-owner transfer. The `kind` selection, explicit `Support` and selected lane roles are frozen by (`dec:graphql:scalar-forms-preparation`), and the fixed authority set and owned-backed lane requirement by (`dec:execution:account-retained-binding`) and (`dec:execution:account-owned-closing`). Settles with (`sig:documents:admission-contract-operations`), (`dec:documents:admission-contract-layers`) and (`sig:execution:account-retained-return-interface`); owned carrier construction awaits (`open:execution:account-owned-promotion`).|
|`ScalarValue`, `AdmittedScalar`, `ScalarOrigin`, `TypedScalarValue`, `TypedScalarResult`, `ResultOrigin`|Frozen result categories and origin roles (`sig:graphql:scalar-forms-operations`), (`dec:graphql:scalar-forms-results`); owned native construction awaits (`open:execution:account-owned-promotion`).|
|`ScalarPartial`, `ScalarFailure`, `coerce_literal`, `coerce_variable`, `adapt_result`, `check_completed`|Partial freeze for provider failure-owner transfer and leaf-reader failure mapping; selected lane receivers and the exact numeric accessor route are frozen. Settles with (`sig:execution:account-retained-return-interface`) and (`sig:composition:mechanisms-leaf-view`).|
|`TypeKind`, `FieldShape`, `ArgumentShape`, `TypeShape`, `DirectiveShape`, `fixed_shape`, `standard_directives`, `meta_fields`, `type_kind_members`, `directive_location_members`|Frozen fixed descriptor inventory; runtime view projection consumes it.|

## Built-in and rich behavior · `sec:graphql:scalar-guide-values`

The built-in non-null routes are exactly (`tab:graphql:scalar-forms-builtins`). `Int` accepts only an ordinary integer in signed 32-bit range; the wire head width does not matter. `Float` input accepts an Int or Float literal and finite ordinary integer or native float, converting integers to correctly rounded binary64; a completed Float must be a finite CBOR float. `String` accepts decoded string literals and CBOR text; `Boolean` accepts booleans and `f4` or `f5`; `ID` accepts string or Int literals and CBOR text or ordinary integers at input, but completed ID is text. All other categories refuse. A finite native float retains its bits and width when borrowed; negative zero remains negative, and integer `-0` has value zero (`dec:graphql:scalar-forms-numbers`), (`dec:graphql:scalar-forms-results`).

Parse an Int token's backed decimal digits by an iterative signed-magnitude accumulator in widening 32-bit logical limbs. Each digit belongs to its logical octet-inspection block; each accumulator step admits one exact multiplication by ten followed by one exact addition of that digit as whole primitives at their logical operand widths. Compare the resulting magnitude with the signed 32-bit bound for its sign before building an Int. Never parse through a host integer to decide that bound (`dec:graphql:scalar-forms-numbers`), (`dec:execution:account-derived-operations`), (`tab:execution:account-primitive-charges`).

For Float and ID, exact division is the binary long division of (`dec:graphql:scalar-forms-numbers`), using only the whole natural primitives of (`dec:execution:account-derived-operations`). With nonnegative A and B, scan B's retained 32-bit limbs to determine normalized bit length, refuse zero B as internal `DivisionByZero` before inspecting A, then scan A. For each A bit from high to low, form R = 2R + bit, compare R with B, subtract B once if R is at least B, and append the selected bit by Q = 2Q + q; both multiplication and addition are charged even for zero operands. Zero A has no bit iterations. Reserve quotient scratch of `max(1, ceil(n/32))` limbs and remainder scratch of `max(1, ceil((b+1)/32))` limbs, each four logical bytes per limb, before iteration for normalized bit lengths n and b. The rounded quotient route instead reserves `max(1, ceil((n+1)/32))` quotient limbs, compares 2R with B and increments Q when greater or when equal with odd Q. A = QB + R and 0 <= R < B; the finite scans and n iterations bound the work. Float applies the sign after nearest-even rounding, preserves negative zero, and refuses an infinite rounded result. ID repeatedly uses this division with divisor ten on its declining quotient, emits digits in reverse and uses `0` for zero; it supplies no plus or leading zero. The scratch closes at the operation's terminal checkpoint. The trace follows the mathematical bit and limb widths, never native word division, a host float conversion or physical backing (`dec:graphql:scalar-forms-numbers`), (`dec:execution:account-operation-traces`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`). Tagged bignums are not built-in integers (`rule:graphql:declared-tag-boundaries`).

For an ID integer, count base-ten digits in a first pass of repeated division by ten until the quotient is zero, counting zero as one digit. Reserve exactly that many logical output octets plus one for a negative sign if needed, then repeat the same divisions from the original borrowed magnitude and fill the result from its end toward its start with each remainder digit. Each division has the quotient/remainder scratch and finite close above; its quotient remains owned until the next division has used it, and the previous scratch closes at that handoff. The second pass and each output write are separate prescribed work, with no price inferred from a host integer-to-string routine. An allocation or close refusal retains the initialized output portion and original authority in `ScalarPartial` (`dec:graphql:scalar-forms-numbers`), (`dec:execution:account-operation-traces`), (`dec:execution:account-retained-binding`).

For Float text, parse backed significand digits into nonnegative M and a signed base-ten exponent e after accounting for the decimal point. If e is nonnegative, form N = M times 10^e and D = 1; otherwise form N = M and D = 10^(-e), multiplying the current exact magnitude by ten once per exponent unit. M = 0 yields signed zero without constructing a power. For positive N and D, obtain their normalized bit lengths n and d, set t = n-d, compare N with D times 2^t when t is nonnegative or N times 2^(-t) with D otherwise, and set k to t or t-1 accordingly; k is the floor binary exponent. For normal range k at least -1022, scale the rational by 2^(52-k), multiplying N when the exponent is nonnegative and D otherwise, then divide and round as above. For k below -1022, scale N by 2^1074, divide and round for the subnormal significand. A rounding carry to 2^53 advances a normal exponent, and a subnormal carry to 2^52 yields the least normal result; a rounded exponent above 1023 refuses infinity. Each power-of-two factor is formed by one exact multiply-by-two per bit, with the next logical capacity reserved before that multiply; each power-of-ten factor likewise has one admitted multiply-by-ten. The current operand bit length plus one for doubling or plus four for multiplication by ten bounds each new scratch capacity in four-byte logical limbs; old backing closes at its replacement checkpoint. The full sequence and its finite closing hold precede native result construction, and no exponent or digit count is converted to a host-width loop bound (`dec:graphql:scalar-forms-numbers`), (`dec:execution:account-derived-operations`), (`dec:execution:account-logical-layout`), (`rule:execution:bounded-logical-work-units`).

For `01` at Float input, N and D are one, k is zero, the normal scaling has 52 exact multiply-by-two steps and the resulting 53-bit numerator gives 53 division bit iterations. Its rounded quotient scratch has two four-byte logical limbs, and its remainder scratch has one. This control fixes a trace from the question rather than a host conversion (`dec:graphql:scalar-forms-numbers`), (`dec:execution:account-derived-operations`).

The rich roster is Bytes, BigInt, Decimal, InsertedDocument, DocumentReference and Document. Bytes is a byte string; BigInt is tag 2 or 3 with retained arbitrary magnitude; Decimal is tag 4 with an exact ordinary-integer exponent and integer-or-bignum coefficient pair. The pair is never rescaled or equated by numeric value. BigInt alone admits an arbitrary backed Int literal, converting nonnegative to tag 2 and a negative value to tag 3 with magnitude `-1-value`. The other rich kinds accept non-null input only from CBOR variables and have no non-null SDL defaults. Their completed result must match their selected contract category; faithful response encoding does not canonicalize it. An explicitly selected deterministic profile checks its own minimal forms without rewriting the value (`def:graphql:scalar-forms-rich-meaning`), (`dec:graphql:scalar-forms-rich-input`), (`dec:graphql:scalar-forms-rich-spelling`).

For a document scalar, the descriptor supplies the BLAKE3-32 algorithm, blob kind, uniqueness true and expected standalone value rule to the composition leaf reader. Unresolved: `LeafContext` with its constructor, `LeafView`, `read_leaf` and `check_inserted` for these three scalar positions. Settles with (`def:composition:mechanisms-leaf-context`) and (`sig:composition:mechanisms-leaf-view`). The `composition-candidates` guide declares those items at `pn_document::composition`; this guide declares no parallel tag parser. Branch-zero insertion retains its unnamed nested value; branch-one insertion checks one complete tag-24 item and its digest over exact child bytes; a reference-only check finishes without following or claiming availability. The child declaration and body findings remain separate from leaf-shape success (`dec:graphql:scalar-forms-document-checks`), (`alg:composition:mechanisms-leaf-read`).

## Fixed material and publication · `sec:graphql:scalar-guide-material`

**Definition (Fixed roster)** · `def:graphql:scalar-guide-roster` The five built-in identities are `.gql-int`, `.gql-float`, `.gql-string`, `.gql-boolean` and `.gql-id`; the eight introspection identities are `.gql-schema`, `.gql-type`, `.gql-typekind`, `.gql-field`, `.gql-inputvalue`, `.gql-enumvalue`, `.gql-directive` and `.gql-directivelocation`, each appended to `io.github.siedelweber.pntransport`. Their edition is `[0, 0, 0]`. Built-in descriptions in that order are `Signed 32-bit integer.`, `Finite binary floating-point value.`, `Unicode text.`, `Boolean truth value.` and `Identifier serialized as text.` Their URL and CDDL query are absent (`tab:graphql:scalar-forms-identities`), (`def:graphql:scalar-forms-builtin-docs`), (`dec:transport:stable-identities`).

The six rich suffixes are `.bytes`, `.bigint`, `.decimal`, `.inserted`, `.referenced` and `.documentleaf`, each with contract version `[0, 0, 0]`. Their descriptions in that order are `Native byte string.`, `Tagged arbitrary-precision integer.`, `Exact decimal exponent and coefficient.`, `Inserted standalone document.`, `BLAKE3-32 blob reference to a standalone document.` and `Inserted standalone document or BLAKE3-32 blob reference.` A consumer may choose another GraphQL name while preserving the descriptor's pinned contract and coercion policy (`tab:graphql:scalar-forms-sources`), (`def:graphql:scalar-forms-rich-docs`), (`dec:transport:stable-identities`).

**Listing (Source recipe)** · `listing:graphql:scalar-guide-source-recipe` The exact source for each rich kind is the UTF-8 head of (`listing:graphql:scalar-forms-head`) with `SUFFIX` replaced by the corresponding suffix without its dot, followed by its one exact entry line in (`tab:graphql:scalar-forms-sources`), and for the three document kinds the entire exact LF-terminated tail of (`listing:graphql:scalar-forms-document-tail`). There is no BOM, blank separator or trailing space. The entry lines are `Bytes = bstr`, `BigInt = #6.2(bstr) / #6.3(bstr)`, `Decimal = #6.4([exponent: int, coefficient: int / #6.2(bstr) / #6.3(bstr)])`, `InsertedDocument = inserted<blake-id, 0, standalone>`, `DocumentReference = referenced<blake-id, 0, standalone>` and `Document = inserted<blake-id, 0, standalone> / referenced<blake-id, 0, standalone>`. The tail and these lines are immutable source bytes, not text generated by a CDDL pretty-printer (`def:graphql:scalar-forms-source`).

Wrap the exact source in a deterministic CDDL document, hash that complete document with the admitted ordinary BLAKE3-32 reading, and construct a deterministic query document carrying the source namespace/version and its `.det` reproducible reference. Encode the entire query document as standard padded RFC 4648 Base64 with zero unused pad bits and prefix `data:application/cbor;base64,`. The complete URL, CDDL and query bytes, real digest and checked source are one fixed definition set; the guide requires independent literal fixture bytes and digest comparison before publication. No placeholder digest, source-only hash or mutable URL qualifies (`alg:graphql:scalar-forms-publication`), (`def:graphql:wire-contract-carrier-forms`), (`dec:graphql:scalar-forms-fixed-material`). Gap: the Scalars design prescribes the URL's form but not its accounted encoding trace. That trace covers the computation of the encoded length from the query length, which needs a division by three, together with the reservation point and the work for each input group. Until the design prescribes it, URL construction has no rendered trace (`dec:execution:account-operation-traces`), (`dec:execution:account-derived-operations`).

The fixed rich contract may be lowered by the served-view owner into an explicit SDL scalar definition carrying the chosen name, description and one `@specifiedBy(url: ...)`. Hand-kept SDL is checked for the same decoded query and declaration agreement while its original bytes remain served. Fixed built-ins and introspection types carry no query and no `specifiedByURL`. Each occurrence requiring fixed-definition preparation pays the document owner's complete preparation trace unless its question supplies a prepared descriptor or the document owner declares a repeated-use relation. A first-use definition assertion does not discount that work; an implementation may reuse physical material only as if the same logical trace were carried out. The scalar package asks the GraphQL package integration writer to connect its fixed definitions; it does not edit the contract-document provider's framing code (`dec:graphql:scalar-forms-lowering`), (`dec:graphql:scalar-forms-fixed-material`), (`dec:execution:account-logical-reuse`), (`rule:graphql:published-sdl-authority`).

## Introspection inventory · `sec:graphql:scalar-guide-introspection`

The fixed object field sequences are: `__Schema` with `description: String`, `types: [__Type!]!`, `queryType: __Type!`, `mutationType: __Type`, `subscriptionType: __Type`, `directives: [__Directive!]!`; `__Type` with `kind: __TypeKind!`, `name: String`, `description: String`, `fields(includeDeprecated: Boolean = false): [__Field!]`, `interfaces: [__Type!]`, `possibleTypes: [__Type!]`, `enumValues(includeDeprecated: Boolean = false): [__EnumValue!]`, `inputFields: [__InputValue!]`, `ofType: __Type`, `specifiedByURL: String`; `__Field` with `name: String!`, `description: String`, `args: [__InputValue!]!`, `type: __Type!`, `isDeprecated: Boolean!`, `deprecationReason: String`; `__InputValue` with `name: String!`, `description: String`, `type: __Type!`, `defaultValue: String`; `__EnumValue` with `name: String!`, `description: String`, `isDeprecated: Boolean!`, `deprecationReason: String`; and `__Directive` with `name: String!`, `description: String`, `locations: [__DirectiveLocation!]!`, `args: [__InputValue!]!`, `isRepeatable: Boolean!` (`tab:graphql:scalar-forms-introspection-fields`).

`__TypeKind` has `SCALAR`, `OBJECT`, `INTERFACE`, `UNION`, `ENUM`, `INPUT_OBJECT`, `LIST`, `NON_NULL` in that order. `__DirectiveLocation` has `QUERY`, `MUTATION`, `SUBSCRIPTION`, `FIELD`, `FRAGMENT_DEFINITION`, `FRAGMENT_SPREAD`, `INLINE_FRAGMENT`, `VARIABLE_DEFINITION`, `SCHEMA`, `SCALAR`, `OBJECT`, `FIELD_DEFINITION`, `ARGUMENT_DEFINITION`, `INTERFACE`, `UNION`, `ENUM`, `ENUM_VALUE`, `INPUT_OBJECT`, `INPUT_FIELD_DEFINITION`; results encode these names as CBOR text. Fixed type descriptions in identity order are `Served schema.`, `GraphQL type.`, `GraphQL type category.`, `Selectable field.`, `Input value definition.`, `Enumeration member.`, `Directive definition.` and `Directive application location.` All fixed fields, arguments and enum members lack descriptions and deprecation, except the two explicit `includeDeprecated` defaults (`def:graphql:scalar-forms-introspection-enums`), (`def:graphql:scalar-forms-introspection-docs`).

The standard directives are nonrepeatable `skip` and `include`, each with required Boolean `if` at `FIELD`, `FRAGMENT_SPREAD` and `INLINE_FRAGMENT`; `deprecated`, with String `reason` defaulting to `"No longer supported"` at `FIELD_DEFINITION` and `ENUM_VALUE`; and `specifiedBy`, with required String `url` at `SCALAR`. Query roots admit `__schema: __Schema!` and `__type(name: String!): __Type`; composite output positions admit `__typename: String!`. These meta-fields are absent from ordinary field inventories. The library contract directive is consumed from its existing definition, not recreated here (`def:graphql:scalar-forms-meta`).

The later view-bound projection uses this inventory with the checked view for all named lookups and enumerations. It exposes wrapper names and descriptions as null, inapplicable category lists as null and applicable empty lists as empty arrays; `NON_NULL` never wraps another `NON_NULL`. Only custom scalars expose their checked URL. It prints an admitted default's retained SDL constant with `RootKind::ConstValue` and `PrinterEdition::V0`, returning CBOR text; absent default yields null and explicit null default yields text `null`. An unrepresentable native default refuses during admission. Disabled schema introspection rejects `__schema` and `__type` before invocation while preserving `__typename`; selection aliases and collected order, not descriptor order, control response objects (`def:graphql:scalar-forms-introspection-projection`), (`dec:graphql:scalar-forms-introspection-values`), (`dec:graphql:scalar-forms-view`).

## Implementation and accounting · `sec:graphql:scalar-guide-recipe`

`descriptors.rs` holds the immutable identity, description and scalar-kind tables and private constructors. `contracts.rs` holds source bytes, independent byte fixtures and `prepare_standard`; it calls the CDDL/query provider through the selected lane and checks fixed relationships before exposing a contract. `coercion.rs` walks parser constants or native views and builds conversions through `NativeBuilder`, with one path for the completed category check. `introspection.rs` holds the immutable vocabulary and metadata tables; served-view and execution facilities consume them later. A returned allocation failure keeps its host-resource cause and partial owner for prepaid finite close (`dec:graphql:scalar-forms-delivery`), (`dec:execution:account-retained-binding`), (`dec:execution:account-release-signals`).

The public entry selects default, bounded or explicitly unbounded allowance once and obtains a root from `LaneAccount::root` or `OwnedAccount::root_lane`; nested and forked operations pass the selected `&Lane<'_>` (`dec:execution:account-shared-borrow`). That receiver selects where a charge is recorded, never its quantity. Admit each logical 1,024-octet block before inspection or copy, each exact natural-number operation as a whole primitive on logical limb widths, and abstract allocation and closing holds before storage acquisition. A structure transition is fixed by the value, independent of executor resumes. Physical cache, source chunking, host layout and first-use consistency checking change no caller charge; the complete CDDL document is hashed as one logical run from its start. Each prescribed action has finite work and any implementation freedom is exercised as if the prescribed trace occurred; no fixed debit covers an outside repetition without a finite logical bound (`prin:execution:make-accounting-fair-and-predictable`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`), (`rule:execution:bounded-logical-work-units`), (`rule:execution:finite-repetition-per-action`), (`dec:execution:account-logical-reuse`).

Descriptor resolution precedes category, head/payload inspection, selected contract checking when rich, conversion and completed-category judgment (`dec:graphql:scalar-forms-logical-sequences`). Resolution compares the full namespaced identity length first by octet trace, then the three edition components as exact naturals, in fixed identity-table order followed by explicit registration order; a checked coordinate uses direct access. The four operations receive such a coordinate, and the ordered search belongs to the served-view facility that holds the registration order (`def:graphql:schema-lookup-operands`), (`tab:graphql:scalar-forms-identities`), (`dec:execution:account-logical-lookup`). A semantic mismatch follows its required operational checks. Exact ceiling use is allowed; refusal of an allowance stops later productive work and resolver calls only under that account, in every lane, while other accounts remain independent (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`), (`rule:execution:no-calls-after-exhaustion`). A bound-lane or foreign reservation substitution first returns the static `account-lane` or `reservation-lane` unsupported cause without consuming or charging either account, except that an already stopped receiver returns its own stop first (`dec:execution:account-capability-identity`). Conversions reserve output and cleanup before digit or byte emission, retain source evidence separately and transfer owned storage only on completion; a failed output sink retains its prefix and closing authority without a completion token (`dec:graphql:scalar-forms-directions`), (`def:transport:foundation-checked-outcomes`).

At a retained owner's prescribed close checkpoint, the release permit records and completes a fresh successful or failed physical outcome once through `succeeded` or `failed`. An outcome recorded earlier is completed through `complete_recorded` without a second signal; failed settlement preserves the original capacity, authority and cause. Drop alone is not a close certificate, and a pending or failed consuming close returns the actual owner (`dec:execution:account-release-signals`), (`dec:execution:account-retained-finish`), (`sig:execution:account-retained-return-interface`).

An `ActionEnded` cause, an allowance refusal, cancellation and a host failure keep their distinct operational class and scope; none is a scalar mismatch. No later productive action or resolver call starts under the account whose allowance was refused. A separate account remains available under its own selection. The scalar layer declares serial work only, so it makes no speculative-result classification or account-only completion claim (`dec:graphql:scalar-forms-account`), (`dec:execution:account-started-failure`), (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`).

## Trace and focused evidence · `sec:graphql:scalar-guide-evidence`

|Region|Governing statement and assertion|Valid neighbour and deliberate broken control|
|------|---------------------------------|---------------------------------------------|
|Fixed descriptors and contracts|Assert all thirteen fixed identities, six exact sources, complete CDDL/query bytes, actual digest and URL relationships in release and debug (`dec:graphql:scalar-forms-fixed-material`).|A correct independently derived fixture beside a one-byte source or digest mutation; the latter panics as a definition fault.|
|Built-in routes|Check category, Int range, Float finiteness and ID text before success (`tab:graphql:scalar-forms-builtins`).|`1a 7f ff ff ff` accepted for Int and `1a 80 00 00 00` refused; `01` admitted as Float input but refused as Float result.|
|Rich routes|Preserve tags, magnitude bytes and decimal pair; deterministic checks reject alternate spelling (`dec:graphql:scalar-forms-rich-spelling`).|`c2 40` and `c3 40` accepted; `c2 42 00 01` retained faithfully but refused under deterministic reading.|
|Document leaves|Selected root, exact embedded item and digest before claims; reference shape alone claims no availability (`dec:graphql:scalar-forms-document-checks`).|One real named insertion with matching bytes beside changed child bytes, and reference shape with no supplied bytes.|
|Introspection|Fixed October 2021 closure and default printer; projection sees only the checked view (`dec:graphql:scalar-forms-view`).|A visible type beside a hidden type and mutation, absent default beside explicit null, aliases beside descriptor order.|
|Accounting|Compare bounded and explicitly unbounded logical charges and stop/close facts (`dec:graphql:scalar-forms-account`).|Sufficient allowance, exact-ceiling use, one-short allowance, a separate account and returned allocation failure; no successful token follows the refused account's stop.|

The focused test file is `packages/graphql-cbor/tests/graphql_scalars.rs`; owner-local support, only under non-default `test-support`, is `packages/graphql-cbor/src/test_support/graphql_scalars.rs`. Because the four coercion operations are crate-visible, the integration test reaches them through public entry points of that support module, which call them on the real account and return their outcome without constructing an admitted scalar of their own. Its `Site` operations are `coerce-literal`, `coerce-variable`, `adapt-result`, `check-completed`, `prepare-scalar-contract` and `inspect-introspection`, with one-based ordinals and the shared `Event`, `Trace`, `SetupFailure` and `Inspection` forms of (`def:testing:shared-events`). The shared fixture file `testing/fixtures/src/graphql_scalars.rs` contains literal independent hex and source bytes, not expected values computed by product code. Restriction expectations are site scoped, including in test crates; one expectation may cover several sites only under one stated invariant (`rule:testing:lint-contract`). The fixture maintainer alone adds its module line (`dec:testing:shared-features`), (`rule:testing:independent-expectations`).

|Case|Exact input and expected claim|Fault and ownership observation|
|----|------------------------------|-------------------------------|
|`int-bounds`|`1a 7f ff ff ff` and `3a 7f ff ff ff` pass; `1a 80 00 00 00` and `3a 80 00 00 00` fail Int.|Native input remains borrowed; no converted owner on refusal.|
|`float-route`|`01` becomes finite Float input but fails completed Float; `f9 3c 00` and `f9 80 00` pass; `f9 7c 00` and `f9 7e 00` fail.|One-short conversion charge stops before output construction.|
|`numeric-division`|Zero numerator, numerator smaller than divisor, exact division, remainder, halfway even/odd quotient, rounding carry and zero-divisor refusal follow the prescribed bit trace.|Compare logical primitive widths, quotient/remainder scratch and finite close; no host division price is assumed (`dec:graphql:scalar-forms-numbers`).|
|`string-bytes-id`|`60` is empty String, `40` empty Bytes; `18 2a` coerces to ID text whose completed encoding is `62 34 32`; `f4` and `f5` pass Boolean, `f7` fails.|Host allocation fault returns an operational stop and closes owned text scratch.|
|`bigint-decimal`|`c2 40`, `c3 40`, `c4 82 20 01` and `c4 82 21 0a` retain distinct forms; `c2 42 00 01` fails deterministic reading only.|Compare faithful versus deterministic routes under the same logical block schedule.|
|`document-leaf`|`d9 ea 61 58 20` plus 32 zero octets is reference shape only; `d9 ea 61 41 00` and `d8 18 40` fail.|Check a real digest-positive insertion and a changed-child-byte mismatch separately; no implicit fetch.|
|`contract-url`|Each of six exact source roots, complete document/query bytes, real digest and decoded URL agree with independent literals.|A one-byte fixed-definition mutation trips the release assertion, not a caller error.|
|`prepared-reuse`|The same selected descriptor, source and support have the same logical charge and held quantities across cold, warm and physically evicted backing; a supplied prepared descriptor pays its prescribed prepared-input trace.|A changed descriptor identity, root or support binding refuses at its ordered comparison without treating a cache hit as a discount (`dec:graphql:scalar-forms-preparation`), (`dec:execution:account-logical-reuse`).|
|`retained-close`|An owner escaping a short lane-handle loan retains its original authority; each successful release is signalled and settled once.|A pending checkpoint and failed physical release return the actual owner and retained cause; a substituted lane or reservation refuses before charge (`verif:execution:account-retained-binding`), (`verif:execution:account-capability-identity`).|
|`view-defaults`|Narrowed view hides a named type and mutation; explicit null prints `null`, absent default yields CBOR null; built-in URL is null and opt-in URL is exact.|Disabled `__schema`/`__type` refuse before invocation while `__typename` remains valid.|

The `document-leaf` positive insertion uses actual admitted hashing and selected-root checking, not only a synthetic shape; unsupported regex or encoded-child capability refuses before a successful insertion claim (`arg:graphql:scalar-forms-domain`), (`verif:graphql:scalar-forms-controls`). A record of the test backing distinguishes real provider paths from the owner-local fault recorder, which only injects its stated condition (`verif:graphql:scalar-forms-view-controls`), (`dec:testing:design-inspection`).

## Verification and integration requests · `sec:graphql:scalar-guide-integration`

Implementation verification selects, from the repository root, `cargo +nightly test -p pn-graphql-cbor --no-default-features --features test-support --offline --locked --profile gate` and the same command with `--release` replacing `--profile gate`, as specified by (`tab:testing:cargo-new`). The selected graph includes the native, document, envelope, CDDL and SDL providers, and focused controls use their actual paths (`rule:practice:documentation-verification`), (`sig:testing:design-measure`).

The `pn-graphql-cbor` package integration writer adds `pub mod scalars;` to `src/lib.rs` and a `src/scalars/mod.rs` containing `pub mod descriptors;`, `pub mod coercion;`, `pub mod contracts;` and `pub mod introspection;`. Its `Cargo.toml` gains `pn-cbor-serde = { workspace = true, features = ["serde", "value", "alloc"] }`, `pn-document = { workspace = true, features = ["naming", "blake3"] }` and `pn-envelope = { workspace = true, features = ["naming", "blake3"] }` for the supplied BLAKE3 naming and query carrier (`dec:composition:naming-blake3-feature`), (`sig:documents:admission-contract-operations`), plus `pn-sdl-serde.workspace = true`. The package's non-default `test-support` feature forwards `pn-cbor-serde/test-support` under (`req:graphql:parser-package-integration`) and has one definition. The root integration writer owns SDL workspace membership, workspace dependency entries and lock edges. The package integration writer adds `#[cfg(feature = "test-support")] pub mod test_support;` to `src/lib.rs`, `pub mod graphql_scalars;` to `src/test_support/mod.rs`, the focused test and the package README entry. The fixture maintainer adds `testing/fixtures/src/graphql_scalars.rs` to its roster, with the fixture crate only as a development dependency of the selected test. The documentation owner adds navigation, the status owner records documentation and implementation states separately, and the testing index owner adds the test-file entry to `docs/testing.md` (`rule:testing:shared-file-owner`), (`rule:testing:test-file-index`), (`rule:practice:development-order`).

The exclusive implementation leaves are `packages/graphql-cbor/src/scalars/descriptors.rs`, `coercion.rs`, `contracts.rs` and `introspection.rs`, with `packages/graphql-cbor/tests/graphql_scalars.rs`, the owner-local support leaf and the literal-fixture leaf named above. The package integration writer owns the shared `src/lib.rs` and `src/scalars/mod.rs` module lines, package manifest, support root and existing shared tests. No edit to `pn-envelope`, `pn-document` or `pn-sdl-serde` is assigned to this guide: their constructors, leaf reader and printer remain with their providers (`dec:graphql:scalar-forms-home`), (`rule:testing:shared-file-owner`).

## Conditions and boundaries · `sec:graphql:scalar-guide-closure`

The fixed built-in and introspection forms create no CDDL carrier or specification URL, while every registered rich scalar requires its pinned query and exact URL. The exact served SDL bytes receive their own blob name, and the provisional document tags are not allocated registry values (`dec:graphql:scalar-forms-lowering`), (`open:graphql:scalar-forms-leaf-allocation`). Before the stable release, identities and editions carry no compatibility promise and no change notice is promised (`dec:transport:stable-identities`), (`dec:transport:separate-reuse`).

Open boundaries are the CDDL/query and checked-contract provider (`sig:documents:admission-contract-operations`), (`dec:documents:admission-contract-layers`); the leaf reader (`sig:composition:mechanisms-leaf-view`); CDDL syntax account binding (`open:cddl:concrete-account-binding`); the fallible owned provider (`open:execution:account-owned-promotion`); provisional leaf allocation (`open:graphql:scalar-forms-leaf-allocation`); and literal Unicode admission at the shared lexer (`open:sdlserde:unicode-contract`). Native String/ID variable admission and fixed built-in descriptors do not await literal Unicode, and fixed Bytes/BigInt/Decimal contracts do not await leaf allocation (`dec:graphql:scalar-forms-delivery`). Every rich contract and every owned conversion awaits the fallible owned provider, while the built-in borrowed-view routes do not.

The fixed-source, result-category, lifetime, close, account and assertion controls are separate claims. Their implementations need actual provider paths and independent vectors before conformance is claimed (`verif:graphql:scalar-forms-controls`), (`verif:graphql:scalar-forms-view-controls`).

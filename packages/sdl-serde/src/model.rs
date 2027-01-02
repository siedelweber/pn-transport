//! Held SDL roots and their components (´[DESIGN-def:sdlserde:model-roots]´).
//!
//! For an optional sequence, `None` means absent and `Some` lends a nonempty slice
//! (´[DESIGN-sig:sdlserde:finished-reading]´) (´[DESIGN-dec:sdlserde:schema-refinements]´).
//!
//! A finished model borrows nothing (´[DESIGN-dec:sdlserde:source-relationship]´).
//! The records here store their own text. A component that can serve as a root
//! is finished together with the surrounding model (´[DESIGN-dec:sdlserde:finished-model-change]´).

use crate::{ConstValue, authored};

/// Operation of a schema root (´[DESIGN-sig:sdlserde:model-types]´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operation {
    /// `query`
    Query,
    /// `mutation`
    Mutation,
    /// `subscription`
    Subscription,
}

/// Location of a directive (´[DESIGN-sig:sdlserde:model-types]´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Location {
    /// `QUERY`
    Query,
    /// `MUTATION`
    Mutation,
    /// `SUBSCRIPTION`
    Subscription,
    /// `FIELD`
    Field,
    /// `FRAGMENT_DEFINITION`
    FragmentDefinition,
    /// `FRAGMENT_SPREAD`
    FragmentSpread,
    /// `INLINE_FRAGMENT`
    InlineFragment,
    /// `VARIABLE_DEFINITION`
    VariableDefinition,
    /// `SCHEMA`
    Schema,
    /// `SCALAR`
    Scalar,
    /// `OBJECT`
    Object,
    /// `FIELD_DEFINITION`
    FieldDefinition,
    /// `ARGUMENT_DEFINITION`
    ArgumentDefinition,
    /// `INTERFACE`
    Interface,
    /// `UNION`
    Union,
    /// `ENUM`
    Enum,
    /// `ENUM_VALUE`
    EnumValue,
    /// `INPUT_OBJECT`
    InputObject,
    /// `INPUT_FIELD_DEFINITION`
    InputFieldDefinition,
}

/// A GraphQL name held as a sequence member (´[DESIGN-sig:sdlserde:finished-reading]´).
#[derive(Debug)]
pub struct Name(String);

impl Name {
    /// Lends the contiguous text of this occurrence.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The selected definition or extension (´[DESIGN-sig:sdlserde:finished-reading]´).
pub enum DefinitionChoice<'a> {
    /// Declares operation roots.
    SchemaDefinition(&'a SchemaDefinition),
    /// Finished schema extension.
    SchemaExtension(&'a SchemaExtension),
    /// Declares a leaf type.
    ScalarDefinition(&'a ScalarDefinition),
    /// Finished scalar extension.
    ScalarExtension(&'a ScalarExtension),
    /// Declares a selectable output type.
    ObjectDefinition(&'a ObjectDefinition),
    /// Finished object extension.
    ObjectExtension(&'a ObjectExtension),
    /// Declares a contract for output types.
    InterfaceDefinition(&'a InterfaceDefinition),
    /// Finished interface extension.
    InterfaceExtension(&'a InterfaceExtension),
    /// Declares the possible object types.
    UnionDefinition(&'a UnionDefinition),
    /// Finished union extension.
    UnionExtension(&'a UnionExtension),
    /// Declares named alternatives.
    EnumDefinition(&'a EnumDefinition),
    /// Finished enum extension.
    EnumExtension(&'a EnumExtension),
    /// Declares a set of input fields.
    InputObjectDefinition(&'a InputObjectDefinition),
    /// Finished input object extension.
    InputObjectExtension(&'a InputObjectExtension),
    /// Declares a directive and its allowed sites.
    DirectiveDefinition(&'a DirectiveDefinition),
}

// Justified: No reading, build, copy or event recovery constructs these nodes yet.
#[expect(dead_code, reason = "No public entry constructs a finished selection yet")]
enum HeldDefinitionChoice {
    SchemaDefinition(SchemaDefinition),
    SchemaExtension(SchemaExtension),
    ScalarDefinition(ScalarDefinition),
    ScalarExtension(ScalarExtension),
    ObjectDefinition(ObjectDefinition),
    ObjectExtension(ObjectExtension),
    InterfaceDefinition(InterfaceDefinition),
    InterfaceExtension(InterfaceExtension),
    UnionDefinition(UnionDefinition),
    UnionExtension(UnionExtension),
    EnumDefinition(EnumDefinition),
    EnumExtension(EnumExtension),
    InputObjectDefinition(InputObjectDefinition),
    InputObjectExtension(InputObjectExtension),
    DirectiveDefinition(DirectiveDefinition),
}

/// The selected type alternative (´[DESIGN-sig:sdlserde:finished-reading]´).
pub enum TypeChoice<'a> {
    /// Refers to a type by its name.
    Named(&'a Named),
    /// Encloses an element type in brackets.
    ListType(&'a ListType),
    /// Excludes null at the outermost level.
    NonNull(&'a NonNull),
}

// Justified: No reading, build, copy or event recovery constructs these nodes yet.
#[expect(dead_code, reason = "No public entry constructs a finished selection yet")]
enum HeldTypeChoice {
    Named(Named),
    ListType(Box<ListType>),
    NonNull(Box<NonNull>),
}

/// Finished document with definitions and extensions in occurrence order (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct Document {
    definitions: Vec<Definition>,
}

impl Document {
    /// Definition and extension occurrences in document order.
    #[must_use]
    pub fn definitions(&self) -> &[Definition] {
        &self.definitions
    }

    /// Gives up this root with its content intact (´[DESIGN-dec:sdlserde:finished-model-change]´).
    #[must_use]
    pub fn into_authored(self) -> authored::Document {
        crate::unwritten(self)
    }
}

/// Finished definition or extension that can stand as a root (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct Definition {
    value: HeldDefinitionChoice,
}

impl Definition {
    /// The selected declaration or extension.
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The signature omits const")]
    pub fn value(&self) -> DefinitionChoice<'_> {
        match &self.value {
            HeldDefinitionChoice::SchemaDefinition(node) => DefinitionChoice::SchemaDefinition(node),
            HeldDefinitionChoice::SchemaExtension(node) => DefinitionChoice::SchemaExtension(node),
            HeldDefinitionChoice::ScalarDefinition(node) => DefinitionChoice::ScalarDefinition(node),
            HeldDefinitionChoice::ScalarExtension(node) => DefinitionChoice::ScalarExtension(node),
            HeldDefinitionChoice::ObjectDefinition(node) => DefinitionChoice::ObjectDefinition(node),
            HeldDefinitionChoice::ObjectExtension(node) => DefinitionChoice::ObjectExtension(node),
            HeldDefinitionChoice::InterfaceDefinition(node) => DefinitionChoice::InterfaceDefinition(node),
            HeldDefinitionChoice::InterfaceExtension(node) => DefinitionChoice::InterfaceExtension(node),
            HeldDefinitionChoice::UnionDefinition(node) => DefinitionChoice::UnionDefinition(node),
            HeldDefinitionChoice::UnionExtension(node) => DefinitionChoice::UnionExtension(node),
            HeldDefinitionChoice::EnumDefinition(node) => DefinitionChoice::EnumDefinition(node),
            HeldDefinitionChoice::EnumExtension(node) => DefinitionChoice::EnumExtension(node),
            HeldDefinitionChoice::InputObjectDefinition(node) => DefinitionChoice::InputObjectDefinition(node),
            HeldDefinitionChoice::InputObjectExtension(node) => DefinitionChoice::InputObjectExtension(node),
            HeldDefinitionChoice::DirectiveDefinition(node) => DefinitionChoice::DirectiveDefinition(node),
        }
    }

    /// Gives up this root with its content intact (´[DESIGN-dec:sdlserde:finished-model-change]´).
    #[must_use]
    pub fn into_authored(self) -> authored::Definition {
        crate::unwritten(self)
    }
}

/// Finished type reference with a name or an outer wrapper (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct TypeReference {
    value: HeldTypeChoice,
}

impl TypeReference {
    /// The selected name or outermost wrapper.
    #[must_use]
    pub fn value(&self) -> TypeChoice<'_> {
        match &self.value {
            HeldTypeChoice::Named(node) => TypeChoice::Named(node),
            HeldTypeChoice::ListType(node) => TypeChoice::ListType(node),
            HeldTypeChoice::NonNull(node) => TypeChoice::NonNull(node),
        }
    }

    /// Gives up this root with its content intact (´[DESIGN-dec:sdlserde:finished-model-change]´).
    #[must_use]
    pub fn into_authored(self) -> authored::TypeReference {
        crate::unwritten(self)
    }
}

/// Finished schema declaration with operation root mappings (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct SchemaDefinition {
    description: Option<String>,
    directives: Option<Vec<Directive>>,
    roots: Vec<RootMapping>,
}

impl SchemaDefinition {
    /// Decoded description, distinguishing absence from an empty string.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// Applied directives in written order, including repeated uses.
    #[must_use]
    pub fn directives(&self) -> Option<&[Directive]> {
        self.directives.as_deref()
    }

    /// Mappings from operations to root type names.
    #[must_use]
    pub fn roots(&self) -> &[RootMapping] {
        &self.roots
    }
}

/// Finished schema extension with directives, root mappings or both (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct SchemaExtension {
    directives: Option<Vec<Directive>>,
    roots: Option<Vec<RootMapping>>,
}

impl SchemaExtension {
    /// Applied directives in written order, including repeated uses.
    #[must_use]
    pub fn directives(&self) -> Option<&[Directive]> {
        self.directives.as_deref()
    }

    /// Mappings from operations to root type names.
    #[must_use]
    pub fn roots(&self) -> Option<&[RootMapping]> {
        self.roots.as_deref()
    }
}

/// Finished scalar declaration for a leaf type (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct ScalarDefinition {
    description: Option<String>,
    name: String,
    directives: Option<Vec<Directive>>,
}

impl ScalarDefinition {
    /// Decoded description, distinguishing absence from an empty string.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// The identifier introduced by this declaration.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Applied directives in written order, including repeated uses.
    #[must_use]
    pub fn directives(&self) -> Option<&[Directive]> {
        self.directives.as_deref()
    }
}

/// Finished scalar extension carrying directives (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct ScalarExtension {
    name: String,
    directives: Vec<Directive>,
}

impl ScalarExtension {
    /// The identifier of the type being extended.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Applied directives in written order, including repeated uses.
    #[must_use]
    pub fn directives(&self) -> &[Directive] {
        &self.directives
    }
}

/// Finished object declaration for a composite output type (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct ObjectDefinition {
    description: Option<String>,
    name: String,
    interfaces: Option<Vec<Name>>,
    directives: Option<Vec<Directive>>,
    fields: Option<Vec<Field>>,
}

impl ObjectDefinition {
    /// Decoded description, distinguishing absence from an empty string.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// The identifier introduced by this declaration.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Implemented interfaces in declaration order.
    #[must_use]
    pub fn interfaces(&self) -> Option<&[Name]> {
        self.interfaces.as_deref()
    }

    /// Applied directives in written order, including repeated uses.
    #[must_use]
    pub fn directives(&self) -> Option<&[Directive]> {
        self.directives.as_deref()
    }

    /// Field declarations in their retained order.
    #[must_use]
    pub fn fields(&self) -> Option<&[Field]> {
        self.fields.as_deref()
    }
}

/// Finished object extension with optional interfaces, directives and fields (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct ObjectExtension {
    name: String,
    interfaces: Option<Vec<Name>>,
    directives: Option<Vec<Directive>>,
    fields: Option<Vec<Field>>,
}

impl ObjectExtension {
    /// The identifier of the type being extended.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Implemented interfaces in declaration order.
    #[must_use]
    pub fn interfaces(&self) -> Option<&[Name]> {
        self.interfaces.as_deref()
    }

    /// Applied directives in written order, including repeated uses.
    #[must_use]
    pub fn directives(&self) -> Option<&[Directive]> {
        self.directives.as_deref()
    }

    /// Field declarations in their retained order.
    #[must_use]
    pub fn fields(&self) -> Option<&[Field]> {
        self.fields.as_deref()
    }
}

/// Finished interface declaration for implementing types (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct InterfaceDefinition {
    description: Option<String>,
    name: String,
    interfaces: Option<Vec<Name>>,
    directives: Option<Vec<Directive>>,
    fields: Option<Vec<Field>>,
}

impl InterfaceDefinition {
    /// Decoded description, distinguishing absence from an empty string.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// The identifier introduced by this declaration.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Implemented interfaces in declaration order.
    #[must_use]
    pub fn interfaces(&self) -> Option<&[Name]> {
        self.interfaces.as_deref()
    }

    /// Applied directives in written order, including repeated uses.
    #[must_use]
    pub fn directives(&self) -> Option<&[Directive]> {
        self.directives.as_deref()
    }

    /// Field declarations in their retained order.
    #[must_use]
    pub fn fields(&self) -> Option<&[Field]> {
        self.fields.as_deref()
    }
}

/// Finished interface extension with optional interfaces, directives and fields (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct InterfaceExtension {
    name: String,
    interfaces: Option<Vec<Name>>,
    directives: Option<Vec<Directive>>,
    fields: Option<Vec<Field>>,
}

impl InterfaceExtension {
    /// The identifier of the type being extended.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Implemented interfaces in declaration order.
    #[must_use]
    pub fn interfaces(&self) -> Option<&[Name]> {
        self.interfaces.as_deref()
    }

    /// Applied directives in written order, including repeated uses.
    #[must_use]
    pub fn directives(&self) -> Option<&[Directive]> {
        self.directives.as_deref()
    }

    /// Field declarations in their retained order.
    #[must_use]
    pub fn fields(&self) -> Option<&[Field]> {
        self.fields.as_deref()
    }
}

/// Finished union declaration naming possible object types (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct UnionDefinition {
    description: Option<String>,
    name: String,
    directives: Option<Vec<Directive>>,
    members: Option<Vec<Name>>,
}

impl UnionDefinition {
    /// Decoded description, distinguishing absence from an empty string.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// The identifier introduced by this declaration.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Applied directives in written order, including repeated uses.
    #[must_use]
    pub fn directives(&self) -> Option<&[Directive]> {
        self.directives.as_deref()
    }

    /// Names of the object types in the union.
    #[must_use]
    pub fn members(&self) -> Option<&[Name]> {
        self.members.as_deref()
    }
}

/// Finished union extension with optional directives and member types (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct UnionExtension {
    name: String,
    directives: Option<Vec<Directive>>,
    members: Option<Vec<Name>>,
}

impl UnionExtension {
    /// The identifier of the type being extended.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Applied directives in written order, including repeated uses.
    #[must_use]
    pub fn directives(&self) -> Option<&[Directive]> {
        self.directives.as_deref()
    }

    /// Names of the object types in the union.
    #[must_use]
    pub fn members(&self) -> Option<&[Name]> {
        self.members.as_deref()
    }
}

/// Finished enum declaration of named alternatives (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct EnumDefinition {
    description: Option<String>,
    name: String,
    directives: Option<Vec<Directive>>,
    values: Option<Vec<EnumMember>>,
}

impl EnumDefinition {
    /// Decoded description, distinguishing absence from an empty string.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// The identifier introduced by this declaration.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Applied directives in written order, including repeated uses.
    #[must_use]
    pub fn directives(&self) -> Option<&[Directive]> {
        self.directives.as_deref()
    }

    /// Declared enumeration members in model order.
    #[must_use]
    pub fn values(&self) -> Option<&[EnumMember]> {
        self.values.as_deref()
    }
}

/// Finished enum extension with optional directives and values (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct EnumExtension {
    name: String,
    directives: Option<Vec<Directive>>,
    values: Option<Vec<EnumMember>>,
}

impl EnumExtension {
    /// The identifier of the type being extended.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Applied directives in written order, including repeated uses.
    #[must_use]
    pub fn directives(&self) -> Option<&[Directive]> {
        self.directives.as_deref()
    }

    /// Declared enumeration members in model order.
    #[must_use]
    pub fn values(&self) -> Option<&[EnumMember]> {
        self.values.as_deref()
    }
}

/// Finished input object declaration of named fields (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct InputObjectDefinition {
    description: Option<String>,
    name: String,
    directives: Option<Vec<Directive>>,
    fields: Option<Vec<InputValue>>,
}

impl InputObjectDefinition {
    /// Decoded description, distinguishing absence from an empty string.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// The identifier introduced by this declaration.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Applied directives in written order, including repeated uses.
    #[must_use]
    pub fn directives(&self) -> Option<&[Directive]> {
        self.directives.as_deref()
    }

    /// Input declarations in their retained order.
    #[must_use]
    pub fn fields(&self) -> Option<&[InputValue]> {
        self.fields.as_deref()
    }
}

/// Finished input object extension with optional directives and fields (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct InputObjectExtension {
    name: String,
    directives: Option<Vec<Directive>>,
    fields: Option<Vec<InputValue>>,
}

impl InputObjectExtension {
    /// The identifier of the type being extended.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Applied directives in written order, including repeated uses.
    #[must_use]
    pub fn directives(&self) -> Option<&[Directive]> {
        self.directives.as_deref()
    }

    /// Input declarations in their retained order.
    #[must_use]
    pub fn fields(&self) -> Option<&[InputValue]> {
        self.fields.as_deref()
    }
}

/// Finished directive declaration with its inputs and permitted sites (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct DirectiveDefinition {
    description: Option<String>,
    name: String,
    arguments: Option<Vec<InputValue>>,
    repeatable: bool,
    locations: Vec<Location>,
}

impl DirectiveDefinition {
    /// Decoded description, distinguishing absence from an empty string.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// The declared directive identifier without the leading `@`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Inputs declared in the argument block.
    #[must_use]
    pub fn arguments(&self) -> Option<&[InputValue]> {
        self.arguments.as_deref()
    }

    /// Whether the declaration includes the `repeatable` keyword.
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The signature omits const")]
    pub fn repeatable(&self) -> bool {
        self.repeatable
    }

    /// Sites at which the directive can be used, in declaration order.
    #[must_use]
    pub fn locations(&self) -> &[Location] {
        &self.locations
    }
}

/// Finished mapping from an operation to its root object (´[DESIGN-sig:sdlserde:finished-reading]´).
#[derive(Debug)]
pub struct RootMapping {
    operation: Operation,
    r#type: String,
}

impl RootMapping {
    /// The operation for which this object serves as the root.
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The signature omits const")]
    pub fn operation(&self) -> Operation {
        self.operation
    }

    /// Name of the object that serves this operation.
    #[must_use]
    pub fn r#type(&self) -> &str {
        &self.r#type
    }
}

/// Finished field declaration on an object or interface (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct Field {
    description: Option<String>,
    name: String,
    arguments: Option<Vec<InputValue>>,
    r#type: TypeReference,
    directives: Option<Vec<Directive>>,
}

impl Field {
    /// Decoded description, distinguishing absence from an empty string.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// The identifier used to select the field.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Inputs declared in the argument block.
    #[must_use]
    pub fn arguments(&self) -> Option<&[InputValue]> {
        self.arguments.as_deref()
    }

    /// The result type, including its wrappers.
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The signature omits const")]
    pub fn r#type(&self) -> &TypeReference {
        &self.r#type
    }

    /// Applied directives in written order, including repeated uses.
    #[must_use]
    pub fn directives(&self) -> Option<&[Directive]> {
        self.directives.as_deref()
    }
}

/// Finished argument or input field declaration with an optional default (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct InputValue {
    description: Option<String>,
    name: String,
    r#type: TypeReference,
    default: Option<ConstValue>,
    directives: Option<Vec<Directive>>,
}

impl InputValue {
    /// Decoded description, distinguishing absence from an empty string.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// The identifier of the argument or input field.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The expected input type, including its wrappers.
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The signature omits const")]
    pub fn r#type(&self) -> &TypeReference {
        &self.r#type
    }

    /// The default constant, with explicit null distinct from absence.
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The signature omits const")]
    pub fn default(&self) -> Option<&ConstValue> {
        self.default.as_ref()
    }

    /// Applied directives in written order, including repeated uses.
    #[must_use]
    pub fn directives(&self) -> Option<&[Directive]> {
        self.directives.as_deref()
    }
}

/// Finished member declared in an enumeration (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct EnumMember {
    description: Option<String>,
    name: String,
    directives: Option<Vec<Directive>>,
}

impl EnumMember {
    /// Decoded description, distinguishing absence from an empty string.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// The identifier declared as an enumeration alternative.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Applied directives in written order, including repeated uses.
    #[must_use]
    pub fn directives(&self) -> Option<&[Directive]> {
        self.directives.as_deref()
    }
}

/// Finished directive applied at one syntax occurrence (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct Directive {
    name: String,
    arguments: Option<Vec<Argument>>,
}

impl Directive {
    /// The applied directive’s identifier without the leading `@`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Supplied argument occurrences in written order.
    #[must_use]
    pub fn arguments(&self) -> Option<&[Argument]> {
        self.arguments.as_deref()
    }
}

/// Finished argument supplied to a directive (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct Argument {
    name: String,
    value: ConstValue,
}

impl Argument {
    /// The input name supplied at the directive use.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The constant supplied for this argument.
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The signature omits const")]
    pub fn value(&self) -> &ConstValue {
        &self.value
    }
}

/// Finished type reference without brackets or a trailing `!` (´[DESIGN-sig:sdlserde:finished-reading]´).
#[derive(Debug)]
pub struct Named {
    name: String,
}

impl Named {
    /// The referenced type’s spelling, without list or nullability markers.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Finished list wrapper around an element type (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct ListType {
    child: TypeReference,
}

impl ListType {
    /// The element type enclosed by the brackets.
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The signature omits const")]
    pub fn child(&self) -> &TypeReference {
        &self.child
    }
}

/// Finished wrapper that excludes null with a trailing `!` (´[DESIGN-sig:sdlserde:finished-reading]´).
pub struct NonNull {
    child: TypeReference,
}

impl NonNull {
    /// The type marked by the trailing `!`.
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The signature omits const")]
    pub fn child(&self) -> &TypeReference {
        &self.child
    }
}

nested_debug!(
    DefinitionChoice<'_>,
    TypeChoice<'_>,
    Document,
    Definition,
    TypeReference,
    SchemaDefinition,
    SchemaExtension,
    ScalarDefinition,
    ScalarExtension,
    ObjectDefinition,
    ObjectExtension,
    InterfaceDefinition,
    InterfaceExtension,
    UnionDefinition,
    UnionExtension,
    EnumDefinition,
    EnumExtension,
    InputObjectDefinition,
    InputObjectExtension,
    DirectiveDefinition,
    Field,
    InputValue,
    EnumMember,
    Directive,
    Argument,
    ListType,
    NonNull,
);

#[cfg(test)]
#[path = "held.rs"]
mod tests;

//! Editable occurrences of SDL syntax (´[DESIGN-dec:sdlserde:finished-model-change]´).
//!
//! For an optional sequence, `None` means absent and `Some(vec![])` means present but empty.
//! (´[DESIGN-sig:sdlserde:model-types]´).
//!
//! A change reaches its own occurrence. The next build judges the whole root (´[DESIGN-dec:sdlserde:finished-model-change]´).
//!
//! A list can take a separate occurrence (´[DESIGN-sig:sdlserde:authored-nesting]´).
//!
//! ```
//! use pn_sdl_serde::authored::{ConstChoice, ConstValue, ListItems, ListValue};
//! let mut list = ListValue { items: ListItems::new(vec![]) };
//! let child = ListValue { items: ListItems::new(vec![]) };
//! list.items.get_mut().push(ConstValue { value: ConstChoice::ListValue(child) });
//! assert_eq!(list.items.get().len(), 1);
//! ```
//!
//! ```compile_fail,E0505
//! use pn_sdl_serde::authored::{ConstChoice, ConstValue, ListItems, ListValue};
//! let mut list = ListValue { items: ListItems::new(vec![]) };
//! list.items.get_mut().push(ConstValue { value: ConstChoice::ListValue(list) });
//! ```
//!
//! Operation and location take listed variants (´[DESIGN-sig:sdlserde:model-types]´).
//!
//! ```
//! use pn_sdl_serde::{Location, Operation, authored::{RootMapping, DirectiveDefinition}};
//! let root = RootMapping { operation: Operation::Query, r#type: "Query".into() };
//! let directive = DirectiveDefinition {
//!     description: None, name: "d".into(), arguments: None, repeatable: false, locations: vec![Location::Field],
//! };
//! assert_eq!(root.operation, Operation::Query);
//! assert_eq!(directive.locations, [Location::Field]);
//! ```
//!
//! Neither role takes text, even when the spelling is listed (´[DESIGN-verif:sdlserde:syntax-qualification]´).
//!
//! ```compile_fail,E0308
//! use pn_sdl_serde::authored::RootMapping;
//! let root = RootMapping { operation: "QUERY", r#type: "Query".into() };
//! ```
//!
//! ```compile_fail,E0308
//! use pn_sdl_serde::authored::RootMapping;
//! let root = RootMapping { operation: "query", r#type: "Query".into() };
//! ```
//!
//! ```compile_fail,E0308
//! use pn_sdl_serde::authored::DirectiveDefinition;
//! let directive = DirectiveDefinition {
//!     description: None, name: "d".into(), arguments: None, repeatable: false, locations: vec!["XYZ"],
//! };
//! ```
//!
//! ```compile_fail,E0308
//! use pn_sdl_serde::authored::DirectiveDefinition;
//! let directive = DirectiveDefinition {
//!     description: None, name: "d".into(), arguments: None, repeatable: false, locations: vec!["FIELD"],
//! };
//! ```
//!
//! The two choices are closed (´[DESIGN-sig:sdlserde:model-types]´).
//!
//! ```
//! use pn_sdl_serde::{Location, Operation};
//! let operation: Operation = Operation::Query;
//! let location: Location = Location::Field;
//! assert_eq!(operation, Operation::Query);
//! assert_eq!(location, Location::Field);
//! ```
//!
//! ```compile_fail,E0599
//! use pn_sdl_serde::Operation;
//! let operation: Operation = Operation::QUERY;
//! ```
//!
//! ```compile_fail,E0599
//! use pn_sdl_serde::Location;
//! let location: Location = Location::Xyz;
//! ```

use super::{Location, Operation};
use std::string::String as Text;

/// Owned type beneath a wrapper (´[DESIGN-sig:sdlserde:authored-nesting]´).
pub struct TypeChild(Box<TypeReference>);

impl TypeChild {
    /// Takes the child whole.
    #[must_use]
    pub fn new(content: TypeReference) -> Self {
        crate::unwritten(content)
    }

    /// Lends the child.
    #[must_use]
    pub fn get(&self) -> &TypeReference {
        &self.0
    }

    /// Lends exclusive access to the child.
    #[must_use]
    pub fn get_mut(&mut self) -> &mut TypeReference {
        &mut self.0
    }

    /// Returns the child.
    #[must_use]
    pub fn into_inner(self) -> TypeReference {
        *self.0
    }
}

/// Owned items of a list (´[DESIGN-sig:sdlserde:authored-nesting]´).
pub struct ListItems(Vec<ConstValue>);

impl ListItems {
    /// Takes the sequence whole.
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The signature omits const")]
    pub fn new(content: Vec<ConstValue>) -> Self {
        Self(content)
    }

    /// Lends the sequence.
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The signature omits const")]
    pub fn get(&self) -> &Vec<ConstValue> {
        &self.0
    }

    /// Lends exclusive access to the sequence.
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The signature omits const")]
    pub fn get_mut(&mut self) -> &mut Vec<ConstValue> {
        &mut self.0
    }

    /// Returns the sequence.
    #[must_use]
    pub fn into_inner(self) -> Vec<ConstValue> {
        self.0
    }
}

/// Owned fields of an object (´[DESIGN-sig:sdlserde:authored-nesting]´).
pub struct ObjectFields(Vec<ObjectField>);

impl ObjectFields {
    /// Takes the sequence whole.
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The signature omits const")]
    pub fn new(content: Vec<ObjectField>) -> Self {
        Self(content)
    }

    /// Lends the sequence.
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The signature omits const")]
    pub fn get(&self) -> &Vec<ObjectField> {
        &self.0
    }

    /// Lends exclusive access to the sequence.
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The signature omits const")]
    pub fn get_mut(&mut self) -> &mut Vec<ObjectField> {
        &mut self.0
    }

    /// Returns the sequence.
    #[must_use]
    pub fn into_inner(self) -> Vec<ObjectField> {
        self.0
    }
}

/// Authored document with definitions and extensions in occurrence order (´[DESIGN-sig:sdlserde:model-types]´).
pub struct Document {
    /// Definition and extension occurrences in document order.
    pub definitions: Vec<Definition>,
}

/// Authored definition or extension that can stand as a root (´[DESIGN-sig:sdlserde:model-types]´).
pub struct Definition {
    /// The selected declaration or extension.
    pub value: DefinitionChoice,
}

/// Authored type reference with a name or an outer wrapper (´[DESIGN-sig:sdlserde:model-types]´).
pub struct TypeReference {
    /// The selected name or outermost wrapper.
    pub value: TypeChoice,
}

/// A constant expression without variables (´[DESIGN-sig:sdlserde:model-types]´).
pub struct ConstValue {
    /// The selected constant alternative, including explicit null.
    pub value: ConstChoice,
}

/// Authored schema declaration with operation root mappings (´[DESIGN-sig:sdlserde:model-types]´).
pub struct SchemaDefinition {
    /// Decoded description, distinguishing absence from an empty string.
    pub description: Option<Text>,
    /// Applied directives in written order, including repeated uses.
    pub directives: Option<Vec<Directive>>,
    /// Mappings from operations to root type names.
    pub roots: Vec<RootMapping>,
}

/// Authored schema extension with optional directives and optional root mappings (´[DESIGN-sig:sdlserde:model-types]´).
pub struct SchemaExtension {
    /// Applied directives in written order, including repeated uses.
    pub directives: Option<Vec<Directive>>,
    /// Mappings from operations to root type names.
    pub roots: Option<Vec<RootMapping>>,
}

/// Authored scalar declaration for a leaf type (´[DESIGN-sig:sdlserde:model-types]´).
pub struct ScalarDefinition {
    /// Decoded description, distinguishing absence from an empty string.
    pub description: Option<Text>,
    /// The identifier introduced by this declaration.
    pub name: Text,
    /// Applied directives in written order, including repeated uses.
    pub directives: Option<Vec<Directive>>,
}

/// Authored scalar extension carrying directives (´[DESIGN-sig:sdlserde:model-types]´).
pub struct ScalarExtension {
    /// The identifier of the type being extended.
    pub name: Text,
    /// Applied directives in written order, including repeated uses.
    pub directives: Vec<Directive>,
}

/// Authored object declaration for a composite output type (´[DESIGN-sig:sdlserde:model-types]´).
pub struct ObjectDefinition {
    /// Decoded description, distinguishing absence from an empty string.
    pub description: Option<Text>,
    /// The identifier introduced by this declaration.
    pub name: Text,
    /// Implemented interfaces in declaration order.
    pub interfaces: Option<Vec<Text>>,
    /// Applied directives in written order, including repeated uses.
    pub directives: Option<Vec<Directive>>,
    /// Field declarations in their retained order.
    pub fields: Option<Vec<Field>>,
}

/// Authored object extension with optional interfaces, directives and fields (´[DESIGN-sig:sdlserde:model-types]´).
pub struct ObjectExtension {
    /// The identifier of the type being extended.
    pub name: Text,
    /// Implemented interfaces in declaration order.
    pub interfaces: Option<Vec<Text>>,
    /// Applied directives in written order, including repeated uses.
    pub directives: Option<Vec<Directive>>,
    /// Field declarations in their retained order.
    pub fields: Option<Vec<Field>>,
}

/// Authored interface declaration for implementing types (´[DESIGN-sig:sdlserde:model-types]´).
pub struct InterfaceDefinition {
    /// Decoded description, distinguishing absence from an empty string.
    pub description: Option<Text>,
    /// The identifier introduced by this declaration.
    pub name: Text,
    /// Implemented interfaces in declaration order.
    pub interfaces: Option<Vec<Text>>,
    /// Applied directives in written order, including repeated uses.
    pub directives: Option<Vec<Directive>>,
    /// Field declarations in their retained order.
    pub fields: Option<Vec<Field>>,
}

/// Authored interface extension with optional interfaces, directives and fields (´[DESIGN-sig:sdlserde:model-types]´).
pub struct InterfaceExtension {
    /// The identifier of the type being extended.
    pub name: Text,
    /// Implemented interfaces in declaration order.
    pub interfaces: Option<Vec<Text>>,
    /// Applied directives in written order, including repeated uses.
    pub directives: Option<Vec<Directive>>,
    /// Field declarations in their retained order.
    pub fields: Option<Vec<Field>>,
}

/// Authored union declaration naming possible object types (´[DESIGN-sig:sdlserde:model-types]´).
pub struct UnionDefinition {
    /// Decoded description, distinguishing absence from an empty string.
    pub description: Option<Text>,
    /// The identifier introduced by this declaration.
    pub name: Text,
    /// Applied directives in written order, including repeated uses.
    pub directives: Option<Vec<Directive>>,
    /// Names of the object types in the union.
    pub members: Option<Vec<Text>>,
}

/// Authored union extension with optional directives and member types (´[DESIGN-sig:sdlserde:model-types]´).
pub struct UnionExtension {
    /// The identifier of the type being extended.
    pub name: Text,
    /// Applied directives in written order, including repeated uses.
    pub directives: Option<Vec<Directive>>,
    /// Names of the object types in the union.
    pub members: Option<Vec<Text>>,
}

/// Authored enum declaration of named alternatives (´[DESIGN-sig:sdlserde:model-types]´).
pub struct EnumDefinition {
    /// Decoded description, distinguishing absence from an empty string.
    pub description: Option<Text>,
    /// The identifier introduced by this declaration.
    pub name: Text,
    /// Applied directives in written order, including repeated uses.
    pub directives: Option<Vec<Directive>>,
    /// Declared enumeration members in model order.
    pub values: Option<Vec<EnumMember>>,
}

/// Authored enum extension with optional directives and values (´[DESIGN-sig:sdlserde:model-types]´).
pub struct EnumExtension {
    /// The identifier of the type being extended.
    pub name: Text,
    /// Applied directives in written order, including repeated uses.
    pub directives: Option<Vec<Directive>>,
    /// Declared enumeration members in model order.
    pub values: Option<Vec<EnumMember>>,
}

/// Authored input object declaration of named fields (´[DESIGN-sig:sdlserde:model-types]´).
pub struct InputObjectDefinition {
    /// Decoded description, distinguishing absence from an empty string.
    pub description: Option<Text>,
    /// The identifier introduced by this declaration.
    pub name: Text,
    /// Applied directives in written order, including repeated uses.
    pub directives: Option<Vec<Directive>>,
    /// Input declarations in their retained order.
    pub fields: Option<Vec<InputValue>>,
}

/// Authored input object extension with optional directives and fields (´[DESIGN-sig:sdlserde:model-types]´).
pub struct InputObjectExtension {
    /// The identifier of the type being extended.
    pub name: Text,
    /// Applied directives in written order, including repeated uses.
    pub directives: Option<Vec<Directive>>,
    /// Input declarations in their retained order.
    pub fields: Option<Vec<InputValue>>,
}

/// Authored directive declaration with its inputs and permitted sites (´[DESIGN-sig:sdlserde:model-types]´).
pub struct DirectiveDefinition {
    /// Decoded description, distinguishing absence from an empty string.
    pub description: Option<Text>,
    /// The declared directive identifier without the leading `@`.
    pub name: Text,
    /// Inputs declared in the argument block.
    pub arguments: Option<Vec<InputValue>>,
    /// Whether the declaration includes the `repeatable` keyword.
    pub repeatable: bool,
    /// Sites at which the directive can be used, in declaration order.
    pub locations: Vec<Location>,
}

/// Authored mapping from an operation to its root object (´[DESIGN-sig:sdlserde:model-types]´).
#[derive(Debug)]
pub struct RootMapping {
    /// The operation for which this object serves as the root.
    pub operation: Operation,
    /// Name of the object that serves this operation.
    pub r#type: Text,
}

/// Authored field declaration on an object or interface (´[DESIGN-sig:sdlserde:model-types]´).
pub struct Field {
    /// Decoded description, distinguishing absence from an empty string.
    pub description: Option<Text>,
    /// The identifier used to select the field.
    pub name: Text,
    /// Inputs declared in the argument block.
    pub arguments: Option<Vec<InputValue>>,
    /// The result type, including its wrappers.
    pub r#type: TypeReference,
    /// Applied directives in written order, including repeated uses.
    pub directives: Option<Vec<Directive>>,
}

/// Authored argument or input field declaration with an optional default (´[DESIGN-sig:sdlserde:model-types]´).
pub struct InputValue {
    /// Decoded description, distinguishing absence from an empty string.
    pub description: Option<Text>,
    /// The identifier of the argument or input field.
    pub name: Text,
    /// The expected input type, including its wrappers.
    pub r#type: TypeReference,
    /// The default constant, with explicit null distinct from absence.
    pub default: Option<ConstValue>,
    /// Applied directives in written order, including repeated uses.
    pub directives: Option<Vec<Directive>>,
}

/// Authored member declared in an enumeration (´[DESIGN-sig:sdlserde:model-types]´).
pub struct EnumMember {
    /// Decoded description, distinguishing absence from an empty string.
    pub description: Option<Text>,
    /// The identifier declared as an enumeration alternative.
    pub name: Text,
    /// Applied directives in written order, including repeated uses.
    pub directives: Option<Vec<Directive>>,
}

/// Authored directive applied at one syntax occurrence (´[DESIGN-sig:sdlserde:model-types]´).
pub struct Directive {
    /// The applied directive’s identifier without the leading `@`.
    pub name: Text,
    /// Supplied argument occurrences in written order.
    pub arguments: Option<Vec<Argument>>,
}

/// Authored argument supplied to a directive (´[DESIGN-sig:sdlserde:model-types]´).
pub struct Argument {
    /// The input name supplied at the directive use.
    pub name: Text,
    /// The constant supplied for this argument.
    pub value: ConstValue,
}

/// A named occurrence in an object constant (´[DESIGN-sig:sdlserde:model-types]´).
pub struct ObjectField {
    /// The member key, which may occur more than once.
    pub name: Text,
    /// The constant at this occurrence of the key.
    pub value: ConstValue,
}

/// Authored type reference without brackets or a trailing `!` (´[DESIGN-sig:sdlserde:model-types]´).
#[derive(Debug)]
pub struct Named {
    /// The referenced type’s spelling, without list or nullability markers.
    pub name: Text,
}

/// Authored list wrapper around an element type (´[DESIGN-sig:sdlserde:model-types]´).
pub struct ListType {
    /// The element type enclosed by the brackets.
    pub child: TypeChild,
}

/// Authored wrapper that excludes null with a trailing `!` (´[DESIGN-sig:sdlserde:model-types]´).
pub struct NonNull {
    /// The type marked by the trailing `!`.
    pub child: TypeChild,
}

/// An integer token of unrestricted magnitude (´[DESIGN-sig:sdlserde:model-types]´).
#[derive(Debug)]
pub struct Integer {
    /// The exact token spelling before any numeric conversion.
    pub lexeme: Text,
}

/// A floating token retaining its exponent and fractional spelling (´[DESIGN-sig:sdlserde:model-types]´).
#[derive(Debug)]
pub struct Float {
    /// The exact token spelling before any numeric conversion.
    pub lexeme: Text,
}

/// Decoded scalar text without its delimiters (´[DESIGN-sig:sdlserde:model-types]´).
#[derive(Debug)]
pub struct String {
    /// Decoded text without delimiters or normalization.
    pub value: Text,
}

/// A literal truth value (´[DESIGN-sig:sdlserde:model-types]´).
pub struct Boolean {
    /// The truth value represented by the keyword, without its spelling.
    pub value: bool,
}

/// An explicit constant distinct from omission (´[DESIGN-sig:sdlserde:model-types]´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Null {}

/// An unquoted enumeration literal (´[DESIGN-sig:sdlserde:model-types]´).
#[derive(Debug)]
pub struct Enum {
    /// The enumeration literal’s spelling, distinct from a quoted string.
    pub name: Text,
}

/// An ordered sequence that may have no items (´[DESIGN-sig:sdlserde:model-types]´).
pub struct ListValue {
    /// Ordered constants, including a possible empty list.
    pub items: ListItems,
}

/// A sequence of named occurrences that keeps duplicates (´[DESIGN-sig:sdlserde:model-types]´).
pub struct ObjectValue {
    /// Members in occurrence order, including repeated names.
    pub fields: ObjectFields,
}

/// Alternatives for an authored definition (´[DESIGN-sig:sdlserde:model-types]´).
pub enum DefinitionChoice {
    /// Declares operation roots.
    SchemaDefinition(SchemaDefinition),
    /// Authored schema extension.
    SchemaExtension(SchemaExtension),
    /// Declares a leaf type.
    ScalarDefinition(ScalarDefinition),
    /// Authored scalar extension.
    ScalarExtension(ScalarExtension),
    /// Declares a selectable output type.
    ObjectDefinition(ObjectDefinition),
    /// Authored object extension.
    ObjectExtension(ObjectExtension),
    /// Declares a contract for output types.
    InterfaceDefinition(InterfaceDefinition),
    /// Authored interface extension.
    InterfaceExtension(InterfaceExtension),
    /// Declares the possible object types.
    UnionDefinition(UnionDefinition),
    /// Authored union extension.
    UnionExtension(UnionExtension),
    /// Declares named alternatives.
    EnumDefinition(EnumDefinition),
    /// Authored enum extension.
    EnumExtension(EnumExtension),
    /// Declares a set of input fields.
    InputObjectDefinition(InputObjectDefinition),
    /// Authored input object extension.
    InputObjectExtension(InputObjectExtension),
    /// Declares a directive and its allowed sites.
    DirectiveDefinition(DirectiveDefinition),
}

/// Alternatives for an authored type reference (´[DESIGN-sig:sdlserde:model-types]´).
pub enum TypeChoice {
    /// Refers to a type by its name.
    Named(Named),
    /// Encloses an element type in brackets.
    ListType(ListType),
    /// Applies a trailing `!` to the child type.
    NonNull(NonNull),
}

/// Alternatives for an authored constant (´[DESIGN-sig:sdlserde:model-types]´).
pub enum ConstChoice {
    /// An integer token of unrestricted magnitude.
    Integer(Integer),
    /// A floating token with its original exponent or fraction.
    Float(Float),
    /// Decoded scalar text without its delimiters.
    String(String),
    /// A literal truth value.
    Boolean(Boolean),
    /// An explicit constant distinct from omission.
    Null(Null),
    /// An unquoted enumeration literal.
    Enum(Enum),
    /// An ordered sequence that may have no items.
    ListValue(ListValue),
    /// A sequence of named occurrences that keeps duplicates.
    ObjectValue(ObjectValue),
}

// A requested width can pad even a single truth value beyond the output bound
// (´[DESIGN-dec:compatibility:public-offered-traits]´).
nested_debug!(Boolean);

nested_debug!(
    TypeChild,
    ListItems,
    ObjectFields,
    Document,
    Definition,
    TypeReference,
    ConstValue,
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
    ObjectField,
    ListType,
    NonNull,
    ListValue,
    ObjectValue,
    DefinitionChoice,
    TypeChoice,
    ConstChoice,
);

#[cfg(test)]
mod tests {
    //! Authoring through both type wrappers (´[DESIGN-dec:sdlserde:finished-model-change]´).

    use super::{ListType, Named, NonNull, TypeChild, TypeChoice, TypeReference};

    fn named(name: &str) -> TypeReference {
        TypeReference {
            value: TypeChoice::Named(Named { name: name.into() }),
        }
    }

    /// ´test:unit:both-wrappers-return-the-edited-child´
    #[test]
    fn both_wrappers_return_the_edited_child() {
        let list = ListType {
            child: TypeChild(Box::new(named("A"))),
        };
        let required = NonNull {
            child: TypeChild(Box::new(named("B"))),
        };
        for (mut child, before, after) in [(list.child, "A", "B"), (required.child, "B", "A")] {
            assert!(
                matches!(&child.get().value, TypeChoice::Named(node) if node.name == before),
                "Original child {before}"
            );
            *child.get_mut() = named(after);
            assert!(
                matches!(child.into_inner().value, TypeChoice::Named(node) if node.name == after),
                "Changed child {after}"
            );
        }
    }
}

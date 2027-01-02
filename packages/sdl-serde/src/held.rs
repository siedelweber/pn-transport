//! GraphQL October 2021 shared role loans (´[DESIGN-listing:sdlserde:model-roles]´).
//! These fixtures check shared access to stored roles (´[DESIGN-sig:sdlserde:finished-reading]´).

use super::*;

fn optional<T: ?Sized>(stored: Option<&T>, loan: Option<&T>, present: bool, role: &str) {
    assert_eq!(loan.is_some(), present, "{role} presence");
    if let (Some(held), Some(lent)) = (stored, loan) {
        assert!(core::ptr::eq(held, lent), "{role} loan");
    }
}

fn named() -> TypeReference {
    TypeReference {
        value: HeldTypeChoice::Named(Named { name: "Text".into() }),
    }
}

fn leaf() -> ConstValue {
    ConstValue::null_for_test()
}

fn input() -> InputValue {
    InputValue {
        description: None,
        name: "arg".into(),
        r#type: named(),
        default: None,
        directives: None,
    }
}

fn field() -> Field {
    Field {
        description: None,
        name: "x".into(),
        arguments: None,
        r#type: named(),
        directives: None,
    }
}

fn root() -> RootMapping {
    RootMapping {
        operation: Operation::Query,
        r#type: "Query".into(),
    }
}

fn directive() -> Directive {
    Directive {
        name: "d".into(),
        arguments: None,
    }
}

fn member() -> EnumMember {
    EnumMember {
        description: None,
        name: "V".into(),
        directives: None,
    }
}

fn argument() -> Argument {
    Argument {
        name: "a".into(),
        value: leaf(),
    }
}

/// ´test:unit:document-lends-definitions-in-place´
#[test]
fn document_lends_definitions_in_place() {
    let document = Document {
        definitions: vec![Definition {
            value: HeldDefinitionChoice::ScalarDefinition(ScalarDefinition {
                description: None,
                name: "Value".into(),
                directives: None,
            }),
        }],
    };
    assert!(
        core::ptr::eq(document.definitions(), document.definitions.as_slice()),
        "Held definitions"
    );
}

/// ´test:unit:choices-lend-the-selected-nodes´
#[test]
fn choices_lend_the_selected_nodes() {
    let definition = Definition {
        value: HeldDefinitionChoice::ScalarDefinition(ScalarDefinition {
            description: None,
            name: "Text".into(),
            directives: None,
        }),
    };
    assert!(
        matches!((&definition.value, definition.value()), (HeldDefinitionChoice::ScalarDefinition(node), DefinitionChoice::ScalarDefinition(loan)) if core::ptr::eq(node, loan)),
        "Scalar definition in place"
    );
    let reference = named();
    assert!(
        matches!((&reference.value, reference.value()), (HeldTypeChoice::Named(node), TypeChoice::Named(loan)) if core::ptr::eq(node, loan)),
        "Named type in place"
    );
}

/// ´test:unit:names-lend-their-spelling´
#[test]
fn names_lend_their_spelling() {
    assert_eq!(Name("ID".into()).as_str(), "ID", "Sequence name");
}

/// ´test:unit:schema-definition-lends-its-roles´
#[test]
fn schema_definition_lends_its_roles() {
    for present in [false, true] {
        let node = SchemaDefinition {
            description: present.then(String::new),
            directives: present.then(|| vec![directive()]),
            roots: vec![root()],
        };
        assert_eq!(node.description(), present.then_some(""), "SchemaDefinition.description");
        optional(
            node.directives.as_deref(),
            node.directives(),
            present,
            "SchemaDefinition.directives",
        );
        assert!(core::ptr::eq(node.roots.as_slice(), node.roots()), "SchemaDefinition.roots");
    }
}

/// ´test:unit:schema-extension-lends-its-roles´
#[test]
fn schema_extension_lends_its_roles() {
    for present in [false, true] {
        let node = SchemaExtension {
            directives: present.then(|| vec![directive()]),
            roots: present.then(|| vec![root()]),
        };
        optional(
            node.directives.as_deref(),
            node.directives(),
            present,
            "SchemaExtension.directives",
        );
        optional(node.roots.as_deref(), node.roots(), present, "SchemaExtension.roots");
    }
}

/// ´test:unit:scalar-definition-lends-its-roles´
#[test]
fn scalar_definition_lends_its_roles() {
    for present in [false, true] {
        let node = ScalarDefinition {
            description: present.then(String::new),
            name: "T".into(),
            directives: present.then(|| vec![directive()]),
        };
        assert_eq!(node.description(), present.then_some(""), "ScalarDefinition.description");
        assert_eq!(node.name(), "T", "ScalarDefinition.name");
        optional(
            node.directives.as_deref(),
            node.directives(),
            present,
            "ScalarDefinition.directives",
        );
    }
}

/// ´test:unit:scalar-extension-lends-its-roles´
#[test]
fn scalar_extension_lends_its_roles() {
    let node = ScalarExtension {
        name: "T".into(),
        directives: vec![directive()],
    };
    assert_eq!(node.name(), "T", "ScalarExtension.name");
    assert!(
        core::ptr::eq(node.directives.as_slice(), node.directives()),
        "ScalarExtension.directives"
    );
}

/// ´test:unit:object-definition-lends-its-roles´
#[test]
fn object_definition_lends_its_roles() {
    for present in [false, true] {
        let node = ObjectDefinition {
            description: present.then(String::new),
            name: "T".into(),
            interfaces: present.then(|| vec![Name("T".into())]),
            directives: present.then(|| vec![directive()]),
            fields: present.then(|| vec![field()]),
        };
        assert_eq!(node.description(), present.then_some(""), "ObjectDefinition.description");
        assert_eq!(node.name(), "T", "ObjectDefinition.name");
        optional(
            node.interfaces.as_deref(),
            node.interfaces(),
            present,
            "ObjectDefinition.interfaces",
        );
        optional(
            node.directives.as_deref(),
            node.directives(),
            present,
            "ObjectDefinition.directives",
        );
        optional(node.fields.as_deref(), node.fields(), present, "ObjectDefinition.fields");
    }
}

/// ´test:unit:object-extension-lends-its-roles´
#[test]
fn object_extension_lends_its_roles() {
    for present in [false, true] {
        let node = ObjectExtension {
            name: "T".into(),
            interfaces: present.then(|| vec![Name("T".into())]),
            directives: present.then(|| vec![directive()]),
            fields: present.then(|| vec![field()]),
        };
        assert_eq!(node.name(), "T", "ObjectExtension.name");
        optional(
            node.interfaces.as_deref(),
            node.interfaces(),
            present,
            "ObjectExtension.interfaces",
        );
        optional(
            node.directives.as_deref(),
            node.directives(),
            present,
            "ObjectExtension.directives",
        );
        optional(node.fields.as_deref(), node.fields(), present, "ObjectExtension.fields");
    }
}

/// ´test:unit:interface-definition-lends-its-roles´
#[test]
fn interface_definition_lends_its_roles() {
    for present in [false, true] {
        let node = InterfaceDefinition {
            description: present.then(String::new),
            name: "T".into(),
            interfaces: present.then(|| vec![Name("T".into())]),
            directives: present.then(|| vec![directive()]),
            fields: present.then(|| vec![field()]),
        };
        assert_eq!(node.description(), present.then_some(""), "InterfaceDefinition.description");
        assert_eq!(node.name(), "T", "InterfaceDefinition.name");
        optional(
            node.interfaces.as_deref(),
            node.interfaces(),
            present,
            "InterfaceDefinition.interfaces",
        );
        optional(
            node.directives.as_deref(),
            node.directives(),
            present,
            "InterfaceDefinition.directives",
        );
        optional(node.fields.as_deref(), node.fields(), present, "InterfaceDefinition.fields");
    }
}

/// ´test:unit:interface-extension-lends-its-roles´
#[test]
fn interface_extension_lends_its_roles() {
    for present in [false, true] {
        let node = InterfaceExtension {
            name: "T".into(),
            interfaces: present.then(|| vec![Name("T".into())]),
            directives: present.then(|| vec![directive()]),
            fields: present.then(|| vec![field()]),
        };
        assert_eq!(node.name(), "T", "InterfaceExtension.name");
        optional(
            node.interfaces.as_deref(),
            node.interfaces(),
            present,
            "InterfaceExtension.interfaces",
        );
        optional(
            node.directives.as_deref(),
            node.directives(),
            present,
            "InterfaceExtension.directives",
        );
        optional(node.fields.as_deref(), node.fields(), present, "InterfaceExtension.fields");
    }
}

/// ´test:unit:union-definition-lends-its-roles´
#[test]
fn union_definition_lends_its_roles() {
    for present in [false, true] {
        let node = UnionDefinition {
            description: present.then(String::new),
            name: "T".into(),
            directives: present.then(|| vec![directive()]),
            members: present.then(|| vec![Name("T".into())]),
        };
        assert_eq!(node.description(), present.then_some(""), "UnionDefinition.description");
        assert_eq!(node.name(), "T", "UnionDefinition.name");
        optional(
            node.directives.as_deref(),
            node.directives(),
            present,
            "UnionDefinition.directives",
        );
        optional(node.members.as_deref(), node.members(), present, "UnionDefinition.members");
    }
}

/// ´test:unit:union-extension-lends-its-roles´
#[test]
fn union_extension_lends_its_roles() {
    for present in [false, true] {
        let node = UnionExtension {
            name: "T".into(),
            directives: present.then(|| vec![directive()]),
            members: present.then(|| vec![Name("T".into())]),
        };
        assert_eq!(node.name(), "T", "UnionExtension.name");
        optional(
            node.directives.as_deref(),
            node.directives(),
            present,
            "UnionExtension.directives",
        );
        optional(node.members.as_deref(), node.members(), present, "UnionExtension.members");
    }
}

/// ´test:unit:enum-definition-lends-its-roles´
#[test]
fn enum_definition_lends_its_roles() {
    for present in [false, true] {
        let node = EnumDefinition {
            description: present.then(String::new),
            name: "T".into(),
            directives: present.then(|| vec![directive()]),
            values: present.then(|| vec![member()]),
        };
        assert_eq!(node.description(), present.then_some(""), "EnumDefinition.description");
        assert_eq!(node.name(), "T", "EnumDefinition.name");
        optional(
            node.directives.as_deref(),
            node.directives(),
            present,
            "EnumDefinition.directives",
        );
        optional(node.values.as_deref(), node.values(), present, "EnumDefinition.values");
    }
}

/// ´test:unit:enum-extension-lends-its-roles´
#[test]
fn enum_extension_lends_its_roles() {
    for present in [false, true] {
        let node = EnumExtension {
            name: "T".into(),
            directives: present.then(|| vec![directive()]),
            values: present.then(|| vec![member()]),
        };
        assert_eq!(node.name(), "T", "EnumExtension.name");
        optional(
            node.directives.as_deref(),
            node.directives(),
            present,
            "EnumExtension.directives",
        );
        optional(node.values.as_deref(), node.values(), present, "EnumExtension.values");
    }
}

/// ´test:unit:input-object-definition-lends-its-roles´
#[test]
fn input_object_definition_lends_its_roles() {
    for present in [false, true] {
        let node = InputObjectDefinition {
            description: present.then(String::new),
            name: "T".into(),
            directives: present.then(|| vec![directive()]),
            fields: present.then(|| vec![input()]),
        };
        assert_eq!(node.description(), present.then_some(""), "InputObjectDefinition.description");
        assert_eq!(node.name(), "T", "InputObjectDefinition.name");
        optional(
            node.directives.as_deref(),
            node.directives(),
            present,
            "InputObjectDefinition.directives",
        );
        optional(node.fields.as_deref(), node.fields(), present, "InputObjectDefinition.fields");
    }
}

/// ´test:unit:input-object-extension-lends-its-roles´
#[test]
fn input_object_extension_lends_its_roles() {
    for present in [false, true] {
        let node = InputObjectExtension {
            name: "T".into(),
            directives: present.then(|| vec![directive()]),
            fields: present.then(|| vec![input()]),
        };
        assert_eq!(node.name(), "T", "InputObjectExtension.name");
        optional(
            node.directives.as_deref(),
            node.directives(),
            present,
            "InputObjectExtension.directives",
        );
        optional(node.fields.as_deref(), node.fields(), present, "InputObjectExtension.fields");
    }
}

/// ´test:unit:directive-definition-lends-its-roles´
#[test]
fn directive_definition_lends_its_roles() {
    for (present, repeatable, expected) in [(false, true, true), (true, false, false)] {
        let node = DirectiveDefinition {
            description: present.then(String::new),
            name: "T".into(),
            arguments: present.then(|| vec![input()]),
            repeatable,
            locations: vec![Location::Field],
        };
        assert_eq!(node.description(), present.then_some(""), "DirectiveDefinition.description");
        assert_eq!(node.name(), "T", "DirectiveDefinition.name");
        optional(
            node.arguments.as_deref(),
            node.arguments(),
            present,
            "DirectiveDefinition.arguments",
        );
        assert_eq!(node.repeatable(), expected, "DirectiveDefinition.repeatable for {repeatable}");
        assert!(
            core::ptr::eq(node.locations.as_slice(), node.locations()),
            "DirectiveDefinition.locations"
        );
    }
}

/// ´test:unit:root-mapping-lends-its-roles´
#[test]
fn root_mapping_lends_its_roles() {
    for (operation, expected) in [
        (Operation::Query, Operation::Query),
        (Operation::Mutation, Operation::Mutation),
        (Operation::Subscription, Operation::Subscription),
    ] {
        let node = RootMapping {
            operation,
            r#type: "T".into(),
        };
        assert_eq!(node.operation(), expected, "RootMapping.operation for {operation:?}");
        assert_eq!(node.r#type(), "T", "RootMapping.type for {operation:?}");
    }
}

/// ´test:unit:field-lends-its-roles´
#[test]
fn field_lends_its_roles() {
    for present in [false, true] {
        let node = Field {
            description: present.then(String::new),
            name: "T".into(),
            arguments: present.then(|| vec![input()]),
            r#type: named(),
            directives: present.then(|| vec![directive()]),
        };
        assert_eq!(node.description(), present.then_some(""), "Field.description");
        assert_eq!(node.name(), "T", "Field.name");
        optional(node.arguments.as_deref(), node.arguments(), present, "Field.arguments");
        assert!(core::ptr::eq(&raw const node.r#type, node.r#type()), "Field.type");
        optional(node.directives.as_deref(), node.directives(), present, "Field.directives");
    }
}

/// ´test:unit:input-value-lends-its-roles´
#[test]
fn input_value_lends_its_roles() {
    for present in [false, true] {
        let node = InputValue {
            description: present.then(String::new),
            name: "T".into(),
            r#type: named(),
            default: present.then(leaf),
            directives: present.then(|| vec![directive()]),
        };
        assert_eq!(node.description(), present.then_some(""), "InputValue.description");
        assert_eq!(node.name(), "T", "InputValue.name");
        assert!(core::ptr::eq(&raw const node.r#type, node.r#type()), "InputValue.type");
        optional(node.default.as_ref(), node.default(), present, "InputValue.default");
        optional(
            node.directives.as_deref(),
            node.directives(),
            present,
            "InputValue.directives",
        );
    }
}

/// ´test:unit:enum-member-lends-its-roles´
#[test]
fn enum_member_lends_its_roles() {
    for present in [false, true] {
        let node = EnumMember {
            description: present.then(String::new),
            name: "T".into(),
            directives: present.then(|| vec![directive()]),
        };
        assert_eq!(node.description(), present.then_some(""), "EnumMember.description");
        assert_eq!(node.name(), "T", "EnumMember.name");
        optional(
            node.directives.as_deref(),
            node.directives(),
            present,
            "EnumMember.directives",
        );
    }
}

/// ´test:unit:directive-lends-its-roles´
#[test]
fn directive_lends_its_roles() {
    for present in [false, true] {
        let node = Directive {
            name: "T".into(),
            arguments: present.then(|| vec![argument()]),
        };
        assert_eq!(node.name(), "T", "Directive.name");
        optional(node.arguments.as_deref(), node.arguments(), present, "Directive.arguments");
    }
}

/// ´test:unit:argument-lends-its-roles´
#[test]
fn argument_lends_its_roles() {
    let node = Argument {
        name: "T".into(),
        value: leaf(),
    };
    assert_eq!(node.name(), "T", "Argument.name");
    assert!(core::ptr::eq(&raw const node.value, node.value()), "Argument.value");
}

/// ´test:unit:named-lends-its-roles´
#[test]
fn named_lends_its_roles() {
    let node = Named { name: "T".into() };
    assert_eq!(node.name(), "T", "Named.name");
}

/// ´test:unit:list-type-lends-its-roles´
#[test]
fn list_type_lends_its_roles() {
    let node = ListType { child: named() };
    assert!(core::ptr::eq(&raw const node.child, node.child()), "ListType.child");
}

/// ´test:unit:non-null-lends-its-roles´
#[test]
fn non_null_lends_its_roles() {
    let node = NonNull { child: named() };
    assert!(core::ptr::eq(&raw const node.child, node.child()), "NonNull.child");
}

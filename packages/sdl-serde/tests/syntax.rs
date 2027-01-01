//! GraphQL October 2021 public syntax contracts (´[DESIGN-verif:sdlserde:syntax-qualification]´).
//! These checks cover author edits, keyword selections and trait bounds
//! (´[DESIGN-dec:compatibility:public-thread-promises]´) (´[DESIGN-dec:compatibility:public-offered-traits]´).

use pn_sdl_serde::{self as s, authored as a};

fn integer(text: &str) -> a::ConstValue {
    a::ConstValue {
        value: a::ConstChoice::Integer(a::Integer { lexeme: text.into() }),
    }
}

/// ´test:integration:list-edits-preserve-the-other-occurrences´
#[test]
fn list_edits_preserve_the_other_occurrences() {
    let mut list = a::ListValue {
        items: a::ListItems::new(vec![]),
    };
    assert!(list.items.get().is_empty(), "An empty list is present");
    list.items.get_mut().push(integer("1"));
    list.items.get_mut().push(integer("1"));
    let items = list.items.get_mut();
    items[0] = integer("01");
    let held = list.items.into_inner();
    assert_eq!(held.len(), 2, "Two occurrences");
    for (node, expected) in held.iter().zip(["01", "1"]) {
        assert!(
            matches!(&node.value, a::ConstChoice::Integer(leaf) if leaf.lexeme == expected),
            "Expected lexeme {expected}"
        );
    }
}

/// ´test:integration:repeated-members-keep-their-own-values´
#[test]
fn repeated_members_keep_their_own_values() {
    let mut object = a::ObjectValue {
        fields: a::ObjectFields::new(vec![]),
    };
    assert!(object.fields.get().is_empty(), "An empty object is present");
    for (key, text) in [("b", "1"), ("a", "2"), ("a", "3")] {
        object.fields.get_mut().push(a::ObjectField {
            name: key.into(),
            value: integer(text),
        });
    }
    object.fields.get_mut()[1].value = integer("-0");
    let fields = object.fields.into_inner();
    assert_eq!(fields.len(), 3, "All occurrences survive");
    for (field, (name, expected)) in fields.iter().zip([("b", "1"), ("a", "-0"), ("a", "3")]) {
        assert_eq!(field.name, name, "Occurrence with integer {expected}");
        assert!(
            matches!(&field.value.value, a::ConstChoice::Integer(node) if node.lexeme == expected),
            "Expected {expected} at {name}"
        );
    }
}

/// ´test:integration:author-can-supply-an-excluded-enum-name´
#[test]
fn author_can_supply_an_excluded_enum_name() {
    let mut member = a::EnumMember {
        description: None,
        name: "true".into(),
        directives: None,
    };
    assert_eq!(member.name, "true", "The author holds the supplied text");
    member.name.make_ascii_uppercase();
    assert_eq!(member.name, "TRUE", "The spelling after conversion to uppercase");
}

/// ´test:integration:all-held-types-can-move-and-be-shared´
#[test]
fn all_held_types_can_move_and_be_shared() {
    fn held<T: core::fmt::Debug + Send + Sync>() {}
    held::<a::Document>();
    held::<a::Definition>();
    held::<a::TypeReference>();
    held::<a::ConstValue>();
    held::<a::SchemaDefinition>();
    held::<a::SchemaExtension>();
    held::<a::ScalarDefinition>();
    held::<a::ScalarExtension>();
    held::<a::ObjectDefinition>();
    held::<a::ObjectExtension>();
    held::<a::InterfaceDefinition>();
    held::<a::InterfaceExtension>();
    held::<a::UnionDefinition>();
    held::<a::UnionExtension>();
    held::<a::EnumDefinition>();
    held::<a::EnumExtension>();
    held::<a::InputObjectDefinition>();
    held::<a::InputObjectExtension>();
    held::<a::DirectiveDefinition>();
    held::<a::RootMapping>();
    held::<a::Field>();
    held::<a::InputValue>();
    held::<a::EnumMember>();
    held::<a::Directive>();
    held::<a::Argument>();
    held::<a::ObjectField>();
    held::<a::Named>();
    held::<a::ListType>();
    held::<a::NonNull>();
    held::<a::Integer>();
    held::<a::Float>();
    held::<a::String>();
    held::<a::Boolean>();
    held::<a::Null>();
    held::<a::Enum>();
    held::<a::ListValue>();
    held::<a::ObjectValue>();
    held::<a::DefinitionChoice>();
    held::<a::TypeChoice>();
    held::<a::ConstChoice>();
    held::<a::TypeChild>();
    held::<a::ListItems>();
    held::<a::ObjectFields>();
    held::<s::Document>();
    held::<s::Definition>();
    held::<s::TypeReference>();
    held::<s::ConstValue>();
    held::<s::SchemaDefinition>();
    held::<s::SchemaExtension>();
    held::<s::ScalarDefinition>();
    held::<s::ScalarExtension>();
    held::<s::ObjectDefinition>();
    held::<s::ObjectExtension>();
    held::<s::InterfaceDefinition>();
    held::<s::InterfaceExtension>();
    held::<s::UnionDefinition>();
    held::<s::UnionExtension>();
    held::<s::EnumDefinition>();
    held::<s::EnumExtension>();
    held::<s::InputObjectDefinition>();
    held::<s::InputObjectExtension>();
    held::<s::DirectiveDefinition>();
    held::<s::RootMapping>();
    held::<s::Field>();
    held::<s::InputValue>();
    held::<s::EnumMember>();
    held::<s::Directive>();
    held::<s::Argument>();
    held::<s::Named>();
    held::<s::ListType>();
    held::<s::NonNull>();
    held::<s::Operation>();
    held::<s::Location>();
    held::<s::Name>();
    held::<s::DefinitionChoice<'_>>();
    held::<s::TypeChoice<'_>>();
    held::<s::ConstView<'_>>();
    held::<s::ConstItems<'_>>();
    held::<s::ConstMembers<'_>>();
}

/// ´test:integration:unit-and-keyword-sets-compare-by-alternative´
#[test]
fn unit_and_keyword_sets_compare_by_alternative() {
    let empty = a::Null {};
    let other = empty;
    assert_eq!(empty, other, "Null has one value");
    let operations = [s::Operation::Query, s::Operation::Mutation, s::Operation::Subscription];
    for (index, &left) in operations.iter().enumerate() {
        for (place, &right) in operations.iter().enumerate() {
            assert_eq!(left == right, index == place, "Operation alternatives {index} and {place}");
        }
    }
    let locations = [
        s::Location::Query,
        s::Location::Mutation,
        s::Location::Subscription,
        s::Location::Field,
        s::Location::FragmentDefinition,
        s::Location::FragmentSpread,
        s::Location::InlineFragment,
        s::Location::VariableDefinition,
        s::Location::Schema,
        s::Location::Scalar,
        s::Location::Object,
        s::Location::FieldDefinition,
        s::Location::ArgumentDefinition,
        s::Location::Interface,
        s::Location::Union,
        s::Location::Enum,
        s::Location::EnumValue,
        s::Location::InputObject,
        s::Location::InputFieldDefinition,
    ];
    for (index, &left) in locations.iter().enumerate() {
        for (place, &right) in locations.iter().enumerate() {
            assert_eq!(left == right, index == place, "Location alternatives {index} and {place}");
        }
    }
}

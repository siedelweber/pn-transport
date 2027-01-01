//! Compile-only consumers of the October 2021 choices and loans (´[DESIGN-listing:sdlserde:model-roles]´).
//! Closed sets (´[DESIGN-dec:compatibility:public-further-alternatives]´).
//! Constant loans (´[DESIGN-sig:sdlserde:constant-view]´).
//! The checks establish types alone (´[DESIGN-verif:sdlserde:syntax-qualification]´).

use pn_sdl_serde::{self as s, authored as a};

/// ´test:integration:authored-definition-matches-in-full´
#[test]
fn authored_definition_matches_in_full() {
    let _: fn(a::DefinitionChoice) = |value| match value {
        a::DefinitionChoice::SchemaDefinition(_)
        | a::DefinitionChoice::SchemaExtension(_)
        | a::DefinitionChoice::ScalarDefinition(_)
        | a::DefinitionChoice::ScalarExtension(_)
        | a::DefinitionChoice::ObjectDefinition(_)
        | a::DefinitionChoice::ObjectExtension(_)
        | a::DefinitionChoice::InterfaceDefinition(_)
        | a::DefinitionChoice::InterfaceExtension(_)
        | a::DefinitionChoice::UnionDefinition(_)
        | a::DefinitionChoice::UnionExtension(_)
        | a::DefinitionChoice::EnumDefinition(_)
        | a::DefinitionChoice::EnumExtension(_)
        | a::DefinitionChoice::InputObjectDefinition(_)
        | a::DefinitionChoice::InputObjectExtension(_)
        | a::DefinitionChoice::DirectiveDefinition(_) => (),
    };
}

/// ´test:integration:held-definition-matches-in-full´
#[test]
fn held_definition_matches_in_full() {
    let _: fn(s::DefinitionChoice<'_>) = |value| match value {
        s::DefinitionChoice::SchemaDefinition(_)
        | s::DefinitionChoice::SchemaExtension(_)
        | s::DefinitionChoice::ScalarDefinition(_)
        | s::DefinitionChoice::ScalarExtension(_)
        | s::DefinitionChoice::ObjectDefinition(_)
        | s::DefinitionChoice::ObjectExtension(_)
        | s::DefinitionChoice::InterfaceDefinition(_)
        | s::DefinitionChoice::InterfaceExtension(_)
        | s::DefinitionChoice::UnionDefinition(_)
        | s::DefinitionChoice::UnionExtension(_)
        | s::DefinitionChoice::EnumDefinition(_)
        | s::DefinitionChoice::EnumExtension(_)
        | s::DefinitionChoice::InputObjectDefinition(_)
        | s::DefinitionChoice::InputObjectExtension(_)
        | s::DefinitionChoice::DirectiveDefinition(_) => (),
    };
}

/// ´test:integration:authored-type-matches-in-full´
#[test]
fn authored_type_matches_in_full() {
    let _: fn(a::TypeChoice) = |value| match value {
        a::TypeChoice::Named(_) | a::TypeChoice::ListType(_) | a::TypeChoice::NonNull(_) => (),
    };
}

/// ´test:integration:held-type-matches-in-full´
#[test]
fn held_type_matches_in_full() {
    let _: fn(s::TypeChoice<'_>) = |value| match value {
        s::TypeChoice::Named(_) | s::TypeChoice::ListType(_) | s::TypeChoice::NonNull(_) => (),
    };
}

/// ´test:integration:authored-const-matches-in-full´
#[test]
fn authored_const_matches_in_full() {
    let _: fn(a::ConstChoice) = |value| match value {
        a::ConstChoice::Integer(_)
        | a::ConstChoice::Float(_)
        | a::ConstChoice::String(_)
        | a::ConstChoice::Boolean(_)
        | a::ConstChoice::Null(_)
        | a::ConstChoice::Enum(_)
        | a::ConstChoice::ListValue(_)
        | a::ConstChoice::ObjectValue(_) => (),
    };
}

/// ´test:integration:operation-matches-in-full´
#[test]
fn operation_matches_in_full() {
    let _: fn(s::Operation) = |value| match value {
        s::Operation::Query | s::Operation::Mutation | s::Operation::Subscription => (),
    };
}

/// ´test:integration:location-matches-in-full´
#[test]
fn location_matches_in_full() {
    let _: fn(s::Location) = |value| match value {
        s::Location::Query
        | s::Location::Mutation
        | s::Location::Subscription
        | s::Location::Field
        | s::Location::FragmentDefinition
        | s::Location::FragmentSpread
        | s::Location::InlineFragment
        | s::Location::VariableDefinition
        | s::Location::Schema
        | s::Location::Scalar
        | s::Location::Object
        | s::Location::FieldDefinition
        | s::Location::ArgumentDefinition
        | s::Location::Interface
        | s::Location::Union
        | s::Location::Enum
        | s::Location::EnumValue
        | s::Location::InputObject
        | s::Location::InputFieldDefinition => (),
    };
}

/// ´test:integration:constant-text-and-children-can-outlast-the-view´
#[test]
fn constant_text_and_children_can_outlast_the_view() {
    fn exact<I: ExactSizeIterator>(items: &I) -> usize {
        items.len()
    }
    fn inspect(value: &s::ConstValue) -> Option<&str> {
        match value.view() {
            s::ConstView::Integer(text) | s::ConstView::Float(text) | s::ConstView::String(text) | s::ConstView::Enum(text) => {
                Some(text)
            }
            s::ConstView::Boolean(_) | s::ConstView::Null => None,
            s::ConstView::List(mut items) => {
                let _remaining = exact(&items);
                items.next().and_then(inspect)
            }
            s::ConstView::Object(mut members) => {
                let _remaining = exact(&members);
                members.next().map(|(key, _)| key)
            }
        }
    }
    let _: fn(&s::ConstValue) -> Option<&str> = inspect;
}

/// ´test:integration:each-finished-root-gives-up-its-own-category´
#[test]
fn each_finished_root_gives_up_its_own_category() {
    let _: fn(s::Document) -> a::Document = s::Document::into_authored;
    let _: fn(s::Definition) -> a::Definition = s::Definition::into_authored;
    let _: fn(s::TypeReference) -> a::TypeReference = s::TypeReference::into_authored;
    let _: fn(s::ConstValue) -> a::ConstValue = s::ConstValue::into_authored;
}

/// ´test:integration:selected-nodes-borrow-the-root´
#[test]
fn selected_nodes_borrow_the_root() {
    let _: fn(&s::Definition) -> s::DefinitionChoice<'_> = s::Definition::value;
    let _: fn(&s::TypeReference) -> s::TypeChoice<'_> = s::TypeReference::value;
    let _: fn(&s::ConstValue) -> s::ConstView<'_> = s::ConstValue::view;
    let _: fn(a::TypeReference) -> a::TypeChild = a::TypeChild::new;
}

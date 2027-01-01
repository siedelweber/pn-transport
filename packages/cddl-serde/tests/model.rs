//! External construction and matching (´[DESIGN-listing:cddl:event-schema]´).
//! These checks cover editing and public bounds (´[DESIGN-dec:cddl:source-and-rendering]´)
//! (´[DESIGN-verif:compatibility:public-alternative-controls]´).

use pn_cddl_serde::{self as c, authored as a};

fn name(text: &str) -> a::Type1 {
    a::Type1 {
        term: a::Term::Name {
            name: text.into(),
            args: None,
        },
        tail: None,
    }
}

/// ´test:integration:alternative-edit-reaches-one-name´
#[test]
fn alternative_edit_reaches_one_name() {
    let mut list = a::Type1List::new(vec![name("x"), name("x")]);
    assert_eq!(list.get().len(), 2, "Two authored alternatives");
    assert!(
        matches!(&list.get()[0].term, a::Term::Name { name, .. } if name == "x"),
        "First spelling"
    );
    list.get_mut()[0] = name("");
    let values = list.into_inner();
    assert!(
        matches!(&values[0].term, a::Term::Name { name, .. } if name.is_empty()),
        "Invalid edit retained"
    );
    assert!(
        matches!(&values[1].term, a::Term::Name { name, .. } if name == "x"),
        "Second spelling"
    );
}

/// ´test:integration:empty-choice-survives-list-edit´
#[test]
fn empty_choice_survives_list_edit() {
    let mut list = a::GroupChoices::new(Vec::new());
    assert!(list.get().is_empty(), "Empty group choice list");
    list.get_mut().push(a::Choice { items: Vec::new() });
    assert!(
        matches!(&list.into_inner()[..], [choice] if choice.items.is_empty()),
        "One empty choice"
    );
}

/// ´test:integration:authored-fields-retain-leaves-and-punctuation´
#[test]
fn authored_fields_retain_leaves_and_punctuation() {
    let item = a::Item {
        entry: a::Entry::Value {
            occur: Some(a::Occurrence::Optional),
            key: Some(a::Key::Bare { name: "x".into() }),
            value: a::Type {
                alternatives: a::Type1List::new(vec![a::Type1 {
                    term: a::Term::Literal {
                        value: a::Literal::Integer { spelling: "0x18".into() },
                    },
                    tail: None,
                }]),
            },
        },
        comma: true,
    };
    assert!(item.comma, "Trailing comma");
    assert!(matches!(&item.entry, a::Entry::Value { .. }), "Value entry");
    if let a::Entry::Value { occur, key, value } = item.entry {
        assert!(matches!(occur, Some(a::Occurrence::Optional)), "Optional member");
        assert!(matches!(key, Some(a::Key::Bare { name }) if name == "x"), "Bare member name");
        assert!(
            matches!(&value.alternatives.get()[0].term, a::Term::Literal { value: a::Literal::Integer { spelling } } if spelling == "0x18"),
            "Integer base retained"
        );
    }
}

/// ´test:integration:syntax-values-cross-threads´
#[test]
fn syntax_values_cross_threads() {
    fn shared<T: Send + Sync + core::fmt::Debug>() {}
    shared::<a::Cddl>();
    shared::<a::TypeFragment>();
    shared::<a::GroupFragment>();
    shared::<a::Comment>();
    shared::<a::Rule>();
    shared::<a::TypeAssign>();
    shared::<a::GroupAssign>();
    shared::<a::Type>();
    shared::<a::Type1>();
    shared::<a::Tail>();
    shared::<a::Term>();
    shared::<a::Group>();
    shared::<a::Choice>();
    shared::<a::Item>();
    shared::<a::Entry>();
    shared::<a::Key>();
    shared::<a::Occurrence>();
    shared::<a::Literal>();
    shared::<a::GroupChoices>();
    shared::<a::Type1List>();
    shared::<c::Cddl>();
    shared::<c::TypeFragment>();
    shared::<c::GroupFragment>();
    shared::<c::Type1>();
    shared::<c::Type1Ref<'_>>();
    shared::<c::ExactFloat>();
    shared::<c::Base>();
    shared::<c::BinaryTarget>();
    shared::<c::BinaryValue>();
    shared::<c::ConversionFailure>();
}

/// ´test:integration:account-size-identity´
#[test]
fn account_size_identity() {
    let reason: c::operation::SizeRefusal = pn_operation_account::SizeRefusal;
    assert_eq!(reason, c::operation::SizeRefusal, "Size refusal identity");
}

/// ´test:integration:closed-syntax-matches´
#[test]
fn closed_syntax_matches() {
    fn rule(value: &a::Rule) -> usize {
        match value {
            a::Rule::TypeRule { .. } => 0,
            a::Rule::GroupRule { .. } => 1,
        }
    }
    fn type_assign(value: a::TypeAssign) -> usize {
        match value {
            a::TypeAssign::Set => 0,
            a::TypeAssign::Extend => 1,
        }
    }
    fn group_assign(value: a::GroupAssign) -> usize {
        match value {
            a::GroupAssign::Set => 0,
            a::GroupAssign::Extend => 1,
        }
    }
    fn tail(value: &a::Tail) -> usize {
        match value {
            a::Tail::Range { .. } => 0,
            a::Tail::Control { .. } => 1,
        }
    }
    fn term(value: &a::Term) -> usize {
        match value {
            a::Term::Literal { .. } => 0,
            a::Term::Name { .. } => 1,
            a::Term::Parenthesized { .. } => 2,
            a::Term::Map { .. } => 3,
            a::Term::Array { .. } => 4,
            a::Term::Unwrap { .. } => 5,
            a::Term::Enumerated { .. } => 6,
            a::Term::EnumeratedName { .. } => 7,
            a::Term::Tagged { .. } => 8,
            a::Term::Major { .. } => 9,
            a::Term::Any => 10,
        }
    }
    fn entry(value: &a::Entry) -> usize {
        match value {
            a::Entry::Value { .. } => 0,
            a::Entry::Nested { .. } => 1,
        }
    }
    fn key(value: &a::Key) -> usize {
        match value {
            a::Key::Arrow { .. } => 0,
            a::Key::Bare { .. } => 1,
            a::Key::Literal { .. } => 2,
        }
    }
    fn occurrence(value: &a::Occurrence) -> usize {
        match value {
            a::Occurrence::Repeat { .. } => 0,
            a::Occurrence::OneOrMore => 1,
            a::Occurrence::Optional => 2,
        }
    }
    fn literal(value: &a::Literal) -> usize {
        match value {
            a::Literal::Integer { .. } => 0,
            a::Literal::Float { .. } => 1,
            a::Literal::Text { .. } => 2,
            a::Literal::Bytes { .. } => 3,
        }
    }

    let body = a::Type {
        alternatives: a::Type1List::new(vec![name("x")]),
    };
    let declaration = a::Rule::TypeRule {
        name: "t".into(),
        params: None,
        assign: a::TypeAssign::Set,
        body,
    };
    assert_eq!(rule(&declaration), 0, "Type rule");
    assert_eq!(type_assign(a::TypeAssign::Extend), 1, "Type extension");
    assert_eq!(group_assign(a::GroupAssign::Set), 0, "Group assignment");
    let range = a::Tail::Range {
        exclusive: true,
        right: a::Term::Any,
    };
    assert_eq!(tail(&range), 0, "Range");
    assert_eq!(term(&a::Term::Any), 10, "Any term");
    let nested = a::Entry::Nested {
        occur: None,
        body: a::Group {
            choices: a::GroupChoices::new(vec![]),
        },
    };
    assert_eq!(entry(&nested), 1, "Nested entry");
    assert_eq!(key(&a::Key::Bare { name: "k".into() }), 1, "Bare key");
    assert_eq!(occurrence(&a::Occurrence::OneOrMore), 1, "One or more");
    assert_eq!(literal(&a::Literal::Float { spelling: "1.0".into() }), 1, "Floating spelling");
}

/// ´test:integration:five-nested-fields-accept-edits´
#[test]
fn five_nested_fields_accept_edits() {
    fn edit(list: &mut a::Type1List, role: &str) {
        assert_eq!(list.get().len(), 1, "{role} initial length");
        list.get_mut().push(name("added"));
        assert_eq!(list.get().len(), 2, "{role} edited length");
        assert!(
            matches!(&list.get()[1].term, a::Term::Name { name, .. } if name == "added"),
            "{role} appended name"
        );
    }

    let mut body = a::Type {
        alternatives: a::Type1List::new(vec![name("first")]),
    };
    edit(&mut body.alternatives, "type");
    for mut term in [
        a::Term::Name {
            name: "t".into(),
            args: Some(a::Type1List::new(vec![name("x")])),
        },
        a::Term::Unwrap {
            name: "u".into(),
            args: Some(a::Type1List::new(vec![name("y")])),
        },
        a::Term::EnumeratedName {
            name: "g".into(),
            args: Some(a::Type1List::new(vec![name("z")])),
        },
    ] {
        let edited = match &mut term {
            a::Term::Name { name, args: Some(list) }
            | a::Term::Unwrap { name, args: Some(list) }
            | a::Term::EnumeratedName { name, args: Some(list) } => {
                edit(list, name);
                true
            }
            _ => false,
        };
        assert!(edited, "Expected named term with arguments");
    }

    let mut group = a::Group {
        choices: a::GroupChoices::new(vec![a::Choice { items: Vec::new() }]),
    };
    let choices: &mut a::GroupChoices = &mut group.choices;
    assert_eq!(choices.get().len(), 1, "Original choice");
    choices.get_mut().clear();
    assert!(choices.get().is_empty(), "Cleared choices");
}

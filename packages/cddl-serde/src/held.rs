//! Storage loans and ownership for the roots of (´[DESIGN-dec:cddl:finished-model]´).
//! Private fixtures exercise representation alone.

use super::{Cddl, GroupFragment, Type1, Type1Ref, TypeFragment, authored};

fn argument() -> authored::Type1 {
    authored::Type1 {
        term: authored::Term::Any,
        tail: None,
    }
}

fn body() -> authored::Type {
    authored::Type {
        alternatives: authored::Type1List::new(vec![argument()]),
    }
}

fn comments() -> Vec<authored::Comment> {
    vec![authored::Comment {
        before: "0".into(),
        body: " head".into(),
    }]
}

/// ´test:unit:document-returns-its-rules-and-comments´
#[test]
fn document_returns_its_rules_and_comments() {
    let document = Cddl {
        content: authored::Cddl {
            rules: vec![authored::Rule::TypeRule {
                name: "x".into(),
                params: None,
                assign: authored::TypeAssign::Set,
                body: body(),
            }],
            comments: comments(),
        },
    };
    assert!(
        core::ptr::eq(&raw const document.content, document.content()),
        "Document content loan"
    );
    let draft = document.into_authored();
    assert_eq!(draft.rules.len(), 1, "Document rule count");
    assert!(
        matches!(&draft.rules[..], [authored::Rule::TypeRule { name, .. }] if name == "x"),
        "Document rule name"
    );
    assert_eq!(draft.comments[0].body, " head", "Document comment");
}

/// ´test:unit:type-fragment-returns-its-body-and-comments´
#[test]
fn type_fragment_returns_its_body_and_comments() {
    let fragment = TypeFragment {
        content: authored::TypeFragment {
            body: body(),
            comments: comments(),
        },
    };
    assert!(
        core::ptr::eq(&raw const fragment.content, fragment.content()),
        "Type fragment loan"
    );
    let draft = fragment.into_authored();
    assert_eq!(draft.comments[0].before, "0", "Type fragment boundary");
    assert_eq!(draft.body.alternatives.get().len(), 1, "Type fragment alternative count");
}

/// ´test:unit:group-fragment-returns-its-body-and-comments´
#[test]
fn group_fragment_returns_its_body_and_comments() {
    let fragment = GroupFragment {
        content: authored::GroupFragment {
            body: authored::Group {
                choices: authored::GroupChoices::new(vec![authored::Choice { items: vec![] }]),
            },
            comments: comments(),
        },
    };
    assert!(
        core::ptr::eq(&raw const fragment.content, fragment.content()),
        "Group fragment loan"
    );
    let draft = fragment.into_authored();
    assert_eq!(draft.comments[0].body, " head", "Group comment");
    assert_eq!(draft.body.choices.get().len(), 1, "Empty choice retained");
}

/// ´test:unit:argument-returns-its-own-term´
#[test]
fn argument_returns_its_own_term() {
    let value = Type1 { content: argument() };
    assert!(core::ptr::eq(&raw const value.content, value.content()), "Argument loan");
    assert!(matches!(value.into_authored().term, authored::Term::Any), "Argument term");
}

/// ´test:unit:loan-points-to-the-stored-term´
#[test]
fn loan_points_to_the_stored_term() {
    let value = argument();
    let loan = Type1Ref { content: &value };
    assert!(core::ptr::eq(&raw const value, loan.content()), "Argument referent");
}

/// ´test:unit:sole-alternative-lends-only-the-unique-term´
#[test]
fn sole_alternative_lends_only_the_unique_term() {
    let fragment = TypeFragment {
        content: authored::TypeFragment {
            body: body(),
            comments: comments(),
        },
    };
    let stored = &raw const fragment.content().body.alternatives.get()[0];
    let loan = fragment.sole_type1();
    assert!(
        loan.is_some_and(|view| core::ptr::eq(view.content(), stored)),
        "Single alternative must lend the stored term"
    );

    let mut pair = fragment.into_authored();
    pair.body.alternatives.get_mut().push(argument());
    let multiple = TypeFragment { content: pair };
    assert!(multiple.sole_type1().is_none(), "Two alternatives must yield no sole term");
}

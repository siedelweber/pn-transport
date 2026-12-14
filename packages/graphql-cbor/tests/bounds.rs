//! graphql-cbor bounds test controls.

use pn_graphql_cbor::{Inspection, Limits, Refusal, Resource, check_default, count, graph, lexical, parse, select};

fn limits() -> Limits {
    Limits {
        source_bytes: 4096,
        tokens: 1024,
        source_nesting: 256,
        selection_depth: 128,
        root_selections: 16,
        fields: 1024,
        aliases: 1024,
        fragment_work: 1024,
    }
}

/// ´test:integration:lexical-agreement-and-order´
#[test]
fn lexical_agreement_and_order() {
    for source in [
        "\u{feff}mutation One { root { child } }",
        "# before carriage\rmutation One { root { child } }",
        "# before newline\nmutation One { root { child } }",
        "# before CRLF\r\nmutation One { root { child } }",
        r#"mutation One { root(arg: """a \""" b""") { child } }"#,
    ] {
        assert!(lexical(source, &limits()).is_ok());
        assert!(async_graphql_parser::parse_query(source).is_ok());
    }
    let source = "mutation One { root { child } }";
    let mut exact = limits();
    exact.source_bytes = source.len();
    exact.tokens = 8;
    assert!(lexical(source, &exact).is_ok());
    exact.source_bytes -= 1;
    assert!(matches!(lexical(source, &exact), Err(Refusal::Limit(Resource::SourceBytes))));
    exact.tokens -= 1;
    assert!(matches!(lexical(source, &exact), Err(Refusal::Limit(Resource::SourceBytes))));
    exact.source_bytes += 1;
    assert!(matches!(lexical(source, &exact), Err(Refusal::Limit(Resource::Tokens))));
    exact.tokens = 5;
    assert!(matches!(
        lexical("mutation One { root } ) extra", &exact),
        Err(Refusal::LexicalSyntax)
    ));
    assert!(matches!(
        lexical("mutation One { root", &limits()),
        Err(Refusal::LexicalSyntax)
    ));
    assert!(matches!(
        lexical("mutation One { root(arg: \"x", &limits()),
        Err(Refusal::LexicalSyntax)
    ));
    let mut nesting = limits();
    nesting.source_nesting = 2;
    assert!(lexical(source, &nesting).is_ok());
    nesting.source_nesting = 1;
    assert!(matches!(
        lexical(source, &nesting),
        Err(Refusal::Limit(Resource::SourceNesting))
    ));
}

/// ´test:integration:typed-parser-depth-and-neighbour´
#[test]
fn typed_parser_depth_and_neighbour() {
    let limits = limits();
    let nested = |depth: usize| {
        let mut source = String::from("mutation One { root { ");
        for _ in 0..depth {
            source.push_str("... on Node { ");
        }
        source.push_str("child");
        source.push_str(&"}".repeat(depth + 2));
        source
    };
    let refusing_depth = (1..=70)
        .find(|&depth| {
            let source = nested(depth);
            matches!(
                parse(lexical(&source, &limits).expect("lexical caps admit nesting")),
                Err(Refusal::ParserDepth)
            )
        })
        .expect("a tested depth reaches the typed parser guard");
    let source = nested(refusing_depth);
    assert!(matches!(
        parse(lexical(&source, &limits).expect("lexical caps admit nesting")),
        Err(Refusal::ParserDepth)
    ));
    let neighbour = nested(refusing_depth - 1);
    let parsed = parse(lexical(&neighbour, &limits).expect("lexical neighbour")).expect("parser neighbour");
    assert!(select(&parsed, Some("One")).is_ok());
}

/// ´test:integration:graph-and-default-bound´
#[test]
fn graph_and_default_bound() {
    let limits = limits();
    let admitted = "mutation One { root { child } }";
    let parsed = parse(lexical(admitted, &limits).expect("lexical valid")).expect("parse valid");
    let reached = graph(select(&parsed, Some("One")).expect("select valid")).expect("graph valid");
    assert!(check_default(count(reached, |_| {}).expect("count valid")).is_ok());

    let missing = "mutation One { root { ...Missing } }";
    let parsed = parse(lexical(missing, &limits).expect("lexical missing")).expect("parse missing");
    assert!(matches!(
        graph(select(&parsed, Some("One")).expect("select missing")),
        Err(Refusal::MissingFragment)
    ));

    let cyclic = "mutation One { root { ...A } } fragment A on Node { ...A }";
    let parsed = parse(lexical(cyclic, &limits).expect("lexical cycle")).expect("parse cycle");
    assert!(matches!(
        graph(select(&parsed, Some("One")).expect("select cycle")),
        Err(Refusal::FragmentCycle)
    ));

    let extra = "mutation One { root { child } } mutation Two { root { child } }";
    let parsed = parse(lexical(extra, &limits).expect("lexical extra")).expect("parse extra");
    let counted = count(
        graph(select(&parsed, Some("One")).expect("select one")).expect("graph one"),
        |_| {},
    )
    .expect("count one");
    assert!(matches!(check_default(counted), Err(Refusal::DefaultDocument)));
    assert!(matches!(select(&parsed, Some("Other")), Err(Refusal::OperationSelection)));
    assert!(matches!(select(&parsed, None), Err(Refusal::OperationSelection)));

    let unreachable = "mutation One { root { child } } fragment Spare on Node { child }";
    let parsed = parse(lexical(unreachable, &limits).expect("lexical spare")).expect("parse spare");
    let counted = count(
        graph(select(&parsed, Some("One")).expect("select spare")).expect("graph spare"),
        |_| {},
    )
    .expect("count spare");
    assert!(matches!(check_default(counted), Err(Refusal::DefaultDocument)));
}

/// ´test:integration:expansion-and-hook-order´
#[test]
// Justified: The resource array contains only the five expanded resource variants.
#[expect(clippy::unreachable, reason = "resource array lists only expanded variants")]
fn expansion_and_hook_order() {
    let source = "mutation One { root { ...Frag ...Frag } } fragment Frag on Node { child: leaf @skip(if: true) }";
    let mut observed = Vec::new();
    let mut limits = limits();
    limits.root_selections = 1;
    limits.fields = 3;
    limits.aliases = 2;
    limits.fragment_work = 2;
    limits.selection_depth = 2;
    let parsed = parse(lexical(source, &limits).expect("lexical repeated")).expect("parse repeated");
    let reached = graph(select(&parsed, Some("One")).expect("select repeated")).expect("graph repeated");
    let counted = count(reached, |item| match item {
        Inspection::Directives(_) => observed.push("directives"),
        Inspection::Field { field, depth } => {
            observed.push(if depth == 1 { "root" } else { "child" });
            if depth == 2 {
                assert_eq!(field.name.node.as_str(), "leaf");
            }
        }
    })
    .expect("count repeated");
    assert_eq!(
        observed,
        [
            "directives",
            "root",
            "directives",
            "directives",
            "child",
            "directives",
            "directives",
            "child"
        ]
    );
    let admitted = check_default(counted).expect("all fragments reached");
    assert!(admitted.reaches("Frag"));
    assert_eq!(admitted.source(), source);
    assert_eq!(
        (
            admitted.counts().roots,
            admitted.counts().fields,
            admitted.counts().aliases,
            admitted.counts().fragment_work
        ),
        (1, 3, 2, 2)
    );

    for (resource, change) in [
        (Resource::RootSelections, 0),
        (Resource::Fields, 2),
        (Resource::Aliases, 1),
        (Resource::FragmentWork, 1),
        (Resource::SelectionDepth, 1),
    ] {
        let mut narrow = limits;
        match resource {
            Resource::RootSelections => narrow.root_selections = change,
            Resource::Fields => narrow.fields = change,
            Resource::Aliases => narrow.aliases = change,
            Resource::FragmentWork => narrow.fragment_work = change,
            Resource::SelectionDepth => narrow.selection_depth = change,
            _ => unreachable!("only expanded resources"),
        }
        let parsed = parse(lexical(source, &narrow).expect("lexical narrow")).expect("parse narrow");
        let reached = graph(select(&parsed, Some("One")).expect("select narrow")).expect("graph narrow");
        assert!(matches!(count(reached, |_| {}), Err(Refusal::Limit(found)) if found == resource));
    }

    let mut narrow = limits;
    narrow.root_selections = 0;
    let parsed = parse(lexical(source, &narrow).expect("lexical root refusal")).expect("parse root refusal");
    let reached = graph(select(&parsed, Some("One")).expect("select root refusal")).expect("graph root refusal");
    let mut before_refusal = Vec::new();
    assert!(matches!(
        count(reached, |item| before_refusal.push(match item {
            Inspection::Directives(_) => "directives",
            Inspection::Field { .. } => "root",
        })),
        Err(Refusal::Limit(Resource::RootSelections))
    ));
    assert_eq!(before_refusal, ["directives", "root"]);
}

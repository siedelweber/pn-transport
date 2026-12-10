//! Bounded GraphQL document parsing without consumer schema or wire policy.
//! The consuming stages keep one source and one immutable set of limits.

#![warn(missing_docs, missing_debug_implementations)]

/// Optional GraphQL execution engine.
#[cfg(feature = "engine")]
pub use async_graphql as engine;
/// GraphQL syntax parser, available in both feature selections.
pub use async_graphql_parser as parser;
/// Optional GraphQL value types.
#[cfg(feature = "engine")]
pub use async_graphql_value as value;

mod expansion;
mod graph;
mod lexical;

use std::collections::BTreeSet;

use async_graphql_parser::{
    Positioned,
    types::{Directive, ExecutableDocument, Field, OperationDefinition},
};

/// Finite ceilings supplied by the consumer for one source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Maximum bytes in the entire source.
    pub source_bytes: usize,
    /// Maximum lexical tokens in the entire source.
    pub tokens: usize,
    /// Maximum open source delimiters.
    pub source_nesting: usize,
    /// Maximum expanded field depth, with a root field at depth one.
    pub selection_depth: usize,
    /// Maximum expanded root field occurrences.
    pub root_selections: usize,
    /// Maximum expanded field occurrences.
    pub fields: usize,
    /// Maximum expanded alias occurrences.
    pub aliases: usize,
    /// Maximum expanded fragment-spread occurrences.
    pub fragment_work: usize,
}

/// The ceiling that refused bounded work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resource {
    /// Whole source bytes.
    SourceBytes,
    /// Lexical tokens.
    Tokens,
    /// Open source delimiters.
    SourceNesting,
    /// Expanded field depth.
    SelectionDepth,
    /// Expanded root fields.
    RootSelections,
    /// Expanded fields.
    Fields,
    /// Expanded aliases.
    Aliases,
    /// Expanded fragment spreads.
    FragmentWork,
}

/// A typed parser refusal without a consumer message or ceiling key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The lexical walk found malformed source.
    LexicalSyntax,
    /// The dependency parser found malformed syntax.
    ParserSyntax,
    /// The dependency parser's typed depth guard refused.
    ParserDepth,
    /// The requested operation could not be selected.
    OperationSelection,
    /// A reached fragment has no definition.
    MissingFragment,
    /// A reached fragment cycle exists.
    FragmentCycle,
    /// A defensive token-bounded graph stack refusal unreachable for a parser-built document.
    GraphWalkLimit,
    /// A caller-supplied ceiling refused.
    Limit(Resource),
    /// An explicit fallible reservation failed.
    Allocation,
    /// The document has another operation or an unreachable fragment.
    DefaultDocument,
}

/// A source that passed the whole-source lexical walk.
#[derive(Debug)]
pub struct Lexed<'s> {
    source: &'s str,
    limits: &'s Limits,
    tokens: usize,
}

/// An owned parsed document tied to its checked source and limits.
#[derive(Debug)]
pub struct Parsed<'s> {
    lexed: Lexed<'s>,
    document: ExecutableDocument,
}

/// The selected operation, borrowing its parsed document.
#[derive(Debug)]
pub struct Selected<'p, 's> {
    parsed: &'p Parsed<'s>,
    operation: &'p OperationDefinition,
}

/// A selected operation whose reachable fragment graph passed inspection.
#[derive(Debug)]
pub struct Reachable<'p, 's> {
    selected: Selected<'p, 's>,
    reached: BTreeSet<&'p str>,
}

/// Expanded occurrence counts for the selected operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counts {
    /// Root field occurrences.
    pub roots: usize,
    /// Field occurrences.
    pub fields: usize,
    /// Alias occurrences.
    pub aliases: usize,
    /// Fragment-spread occurrences.
    pub fragment_work: usize,
}

/// A reached directive group or field reported during expansion.
#[derive(Debug)]
pub enum Inspection<'a> {
    /// Directives on one reached selection, before that selection's charge.
    Directives(&'a [Positioned<Directive>]),
    /// A reached field after depth, field and alias checks, before root checks.
    Field {
        /// The field's parsed node.
        field: &'a Field,
        /// Its expanded depth, with root at one.
        depth: usize,
    },
}

/// Counts from one selected operation and its reached fragments.
#[derive(Debug)]
pub struct Counted<'p, 's> {
    reachable: Reachable<'p, 's>,
    counts: Counts,
}

/// A completely checked document that alone exposes the parsed AST.
#[derive(Debug)]
pub struct Admitted<'p, 's> {
    counted: Counted<'p, 's>,
}

/// Check whole-source bytes, tokens, syntax and delimiter nesting before parsing.
///
/// # Errors
/// Returns a typed lexical, limit or reservation refusal on the first reached fault.
pub fn lexical<'s>(source: &'s str, limits: &'s Limits) -> Result<Lexed<'s>, Refusal> {
    lexical::walk(source, limits).map(|tokens| Lexed { source, limits, tokens })
}

/// Parse a lexically checked source with the locked dependency grammar.
///
/// # Errors
/// Returns typed parser syntax or depth refusals.
pub fn parse(lexed: Lexed<'_>) -> Result<Parsed<'_>, Refusal> {
    let document = async_graphql_parser::parse_query(lexed.source).map_err(|error| match error {
        async_graphql_parser::Error::RecursionLimitExceeded => Refusal::ParserDepth,
        _ => Refusal::ParserSyntax,
    })?;
    Ok(Parsed { lexed, document })
}

/// Select an operation using GraphQL operation-name cases.
///
/// # Errors
/// Returns `OperationSelection` if the name and document do not select one operation.
pub fn select<'p, 's>(parsed: &'p Parsed<'s>, name: Option<&str>) -> Result<Selected<'p, 's>, Refusal> {
    graph::select(parsed, name)
}

/// Check the selected operation's reachable fragment graph before expansion.
///
/// # Errors
/// Returns missing-fragment, cycle, graph-stack or allocation refusals.
pub fn graph<'p, 's>(selected: Selected<'p, 's>) -> Result<Reachable<'p, 's>, Refusal> {
    graph::walk(selected)
}

/// Count unpruned field, alias, root and fragment occurrences.
///
/// # Errors
/// Returns the first expanded limit or fallible-reservation refusal.
pub fn count<'p, 's>(graph: Reachable<'p, 's>, inspect: impl FnMut(Inspection<'_>)) -> Result<Counted<'p, 's>, Refusal> {
    expansion::walk(graph, inspect)
}

/// Refuse uncounted operations and fragment definitions after expansion.
///
/// # Errors
/// Returns `DefaultDocument` for more than one operation or an unreachable fragment.
pub fn check_default<'p, 's>(counted: Counted<'p, 's>) -> Result<Admitted<'p, 's>, Refusal> {
    expansion::check_default(counted)
}

impl<'p, 's> Admitted<'p, 's> {
    /// Returns the original whole source.
    #[must_use]
    pub fn source(&self) -> &'s str {
        self.counted.reachable.selected.parsed.lexed.source
    }

    /// Returns the checked parsed document.
    #[must_use]
    pub fn document(&self) -> &'p ExecutableDocument {
        &self.counted.reachable.selected.parsed.document
    }

    /// Returns the selected operation.
    #[must_use]
    pub fn operation(&self) -> &'p OperationDefinition {
        self.counted.reachable.selected.operation
    }

    /// Returns expanded occurrence counts.
    #[must_use]
    pub fn counts(&self) -> &Counts {
        &self.counted.counts
    }

    /// Whether a fragment definition was syntactically reached.
    #[must_use]
    pub fn reaches(&self, fragment_name: &str) -> bool {
        self.counted.reachable.reached.contains(fragment_name)
    }
}

use std::collections::BTreeSet;

use async_graphql_parser::types::{DocumentOperations, Selection, SelectionSet};

use crate::{Parsed, Reachable, Refusal, Selected};

pub(crate) fn select<'p, 's>(parsed: &'p Parsed<'s>, name: Option<&str>) -> Result<Selected<'p, 's>, Refusal> {
    let operation = match (&parsed.document.operations, name) {
        (DocumentOperations::Single(operation), None) => &operation.node,
        (DocumentOperations::Multiple(operations), Some(name)) => operations
            .iter()
            .find(|(key, _)| key.as_str() == name)
            .map(|(_, operation)| &operation.node)
            .ok_or(Refusal::OperationSelection)?,
        (DocumentOperations::Multiple(operations), None) if operations.len() == 1 => operations
            .values()
            .next()
            .map(|operation| &operation.node)
            .ok_or(Refusal::OperationSelection)?,
        _ => return Err(Refusal::OperationSelection),
    };
    Ok(Selected { parsed, operation })
}

pub(crate) fn fragment_set<'a>(
    document: &'a async_graphql_parser::types::ExecutableDocument,
    name: &str,
) -> Result<&'a SelectionSet, Refusal> {
    document
        .fragments
        .iter()
        .find(|(key, _)| key.as_str() == name)
        .map(|(_, fragment)| &fragment.node.selection_set.node)
        .ok_or(Refusal::MissingFragment)
}

struct Frame<'a> {
    name: Option<&'a str>,
    set: &'a SelectionSet,
    next: usize,
}

pub(crate) fn walk<'p, 's>(selected: Selected<'p, 's>) -> Result<Reachable<'p, 's>, Refusal> {
    let document = &selected.parsed.document;
    let mut stack = Vec::new();
    stack.try_reserve(1).map_err(|_| Refusal::Allocation)?;
    stack.push(Frame {
        name: None,
        set: &selected.operation.selection_set.node,
        next: 0,
    });
    let mut active = BTreeSet::new();
    let mut complete = BTreeSet::new();
    while let Some(frame) = stack.last_mut() {
        if frame.next == frame.set.items.len() {
            if let Some(name) = frame.name {
                active.remove(name);
                complete.insert(name);
            }
            stack.pop();
            continue;
        }
        let selection = &frame.set.items[frame.next].node;
        frame.next += 1;
        let (name, set) = match selection {
            Selection::FragmentSpread(spread) => {
                let name = spread.node.fragment_name.node.as_str();
                (Some(name), fragment_set(document, name)?)
            }
            Selection::InlineFragment(fragment) => (None, &fragment.node.selection_set.node),
            Selection::Field(field) => (None, &field.node.selection_set.node),
        };
        if let Some(name) = name {
            if active.contains(name) {
                return Err(Refusal::FragmentCycle);
            }
            if complete.contains(name) {
                continue;
            }
            active.insert(name);
        }
        if stack.len() >= selected.parsed.lexed.tokens {
            return Err(Refusal::GraphWalkLimit);
        }
        stack.try_reserve(1).map_err(|_| Refusal::Allocation)?;
        stack.push(Frame { name, set, next: 0 });
    }
    Ok(Reachable {
        selected,
        reached: complete,
    })
}

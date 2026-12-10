use async_graphql_parser::types::{DocumentOperations, Selection, SelectionSet};

use crate::{Admitted, Counted, Counts, Inspection, Reachable, Refusal, Resource, graph::fragment_set};

struct Frame<'a> {
    set: &'a SelectionSet,
    next: usize,
    depth: usize,
}

pub(crate) fn walk<'p, 's>(
    reachable: Reachable<'p, 's>,
    mut inspect: impl FnMut(Inspection<'_>),
) -> Result<Counted<'p, 's>, Refusal> {
    let document = &reachable.selected.parsed.document;
    let limits = reachable.selected.parsed.lexed.limits;
    let mut stack = Vec::new();
    stack.try_reserve(1).map_err(|_| Refusal::Allocation)?;
    stack.push(Frame {
        set: &reachable.selected.operation.selection_set.node,
        next: 0,
        depth: 0,
    });
    let mut counts = Counts {
        roots: 0,
        fields: 0,
        aliases: 0,
        fragment_work: 0,
    };
    while let Some(frame) = stack.last_mut() {
        if frame.next == frame.set.items.len() {
            stack.pop();
            continue;
        }
        let selection = &frame.set.items[frame.next].node;
        frame.next += 1;
        let depth = frame.depth;
        let directives = match selection {
            Selection::FragmentSpread(spread) => &spread.node.directives,
            Selection::InlineFragment(fragment) => &fragment.node.directives,
            Selection::Field(field) => &field.node.directives,
        };
        inspect(Inspection::Directives(directives));
        match selection {
            Selection::FragmentSpread(spread) => {
                counts.fragment_work = counts
                    .fragment_work
                    .checked_add(1)
                    .ok_or(Refusal::Limit(Resource::FragmentWork))?;
                if counts.fragment_work > limits.fragment_work {
                    return Err(Refusal::Limit(Resource::FragmentWork));
                }
                let set = fragment_set(document, spread.node.fragment_name.node.as_str())?;
                stack.try_reserve(1).map_err(|_| Refusal::Allocation)?;
                stack.push(Frame { set, next: 0, depth });
            }
            Selection::InlineFragment(fragment) => {
                stack.try_reserve(1).map_err(|_| Refusal::Allocation)?;
                stack.push(Frame {
                    set: &fragment.node.selection_set.node,
                    next: 0,
                    depth,
                });
            }
            Selection::Field(field) => {
                let next_depth = depth.checked_add(1).ok_or(Refusal::Limit(Resource::SelectionDepth))?;
                if next_depth > limits.selection_depth {
                    return Err(Refusal::Limit(Resource::SelectionDepth));
                }
                counts.fields = counts.fields.checked_add(1).ok_or(Refusal::Limit(Resource::Fields))?;
                if counts.fields > limits.fields {
                    return Err(Refusal::Limit(Resource::Fields));
                }
                if field.node.alias.is_some() {
                    counts.aliases = counts.aliases.checked_add(1).ok_or(Refusal::Limit(Resource::Aliases))?;
                    if counts.aliases > limits.aliases {
                        return Err(Refusal::Limit(Resource::Aliases));
                    }
                }
                inspect(Inspection::Field {
                    field: &field.node,
                    depth: next_depth,
                });
                if next_depth == 1 {
                    counts.roots = counts.roots.checked_add(1).ok_or(Refusal::Limit(Resource::RootSelections))?;
                    if counts.roots > limits.root_selections {
                        return Err(Refusal::Limit(Resource::RootSelections));
                    }
                }
                if !field.node.selection_set.node.items.is_empty() {
                    stack.try_reserve(1).map_err(|_| Refusal::Allocation)?;
                    stack.push(Frame {
                        set: &field.node.selection_set.node,
                        next: 0,
                        depth: next_depth,
                    });
                }
            }
        }
    }
    Ok(Counted { reachable, counts })
}

pub(crate) fn check_default<'p, 's>(counted: Counted<'p, 's>) -> Result<Admitted<'p, 's>, Refusal> {
    let document = &counted.reachable.selected.parsed.document;
    if matches!(&document.operations, DocumentOperations::Multiple(operations) if operations.len() > 1)
        || document
            .fragments
            .keys()
            .any(|name| !counted.reachable.reached.contains(name.as_str()))
    {
        return Err(Refusal::DefaultDocument);
    }
    Ok(Admitted { counted })
}

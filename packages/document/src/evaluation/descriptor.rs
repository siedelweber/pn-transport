//! Descriptor data validation after CDDL singleton extraction.

use std::borrow::Cow;

use pn_cddl_serde::Span;

/// One already extracted descriptor literal, retaining its exact scalar kind.
#[derive(Debug)]
// Justified: The selected-root preparation join will consume the located extracted value under def:constraints:guide-extension-carriers.
#[expect(
    dead_code,
    reason = "def:constraints:guide-extension-carriers is consumed by admitted supplier preparation"
)]
pub(super) struct DescriptorConfig<'contract> {
    pub(super) span: Span,
    pub(super) value: ConfigurationValue<'contract>,
}

/// The descriptor's singleton data vocabulary.
#[derive(Debug)]
// Justified: The admitted supplier join will consume every singleton scalar kind under def:constraints:guide-extension-carriers.
#[expect(
    dead_code,
    reason = "def:constraints:guide-extension-carriers retains the full singleton literal vocabulary"
)]
pub(super) enum ConfigurationValue<'contract> {
    Unsigned(u64),
    NegativeArgument(u64),
    Text(Cow<'contract, str>),
    Bytes(Cow<'contract, [u8]>),
    Boolean(bool),
    Null,
    Array(Vec<DescriptorConfig<'contract>>),
}

/// The refusal class of an outer descriptor inspection; it carries no source
/// location until the joined preparation failure supplies one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DescriptorRefusal {
    Header,
    Shape,
    Arity,
    Literal,
    LocalIdSyntax,
    DuplicateId,
    Unsupported,
}

/// The accepted header's exact spelling and provisional edition.
pub(super) const VOCABULARY: &str = "io.github.siedelweber.pntransport.constraints";

fn array<'value, 'contract>(
    value: &'value DescriptorConfig<'contract>,
) -> Result<&'value [DescriptorConfig<'contract>], DescriptorRefusal> {
    match &value.value {
        ConfigurationValue::Array(items) => Ok(items),
        _ => Err(DescriptorRefusal::Shape),
    }
}

fn text<'value>(value: &'value DescriptorConfig<'_>) -> Result<&'value str, DescriptorRefusal> {
    match &value.value {
        ConfigurationValue::Text(value) => Ok(value),
        _ => Err(DescriptorRefusal::Literal),
    }
}

fn local_id<'value>(value: &'value DescriptorConfig<'_>) -> Result<&'value str, DescriptorRefusal> {
    let id = text(value)?;
    let mut octets = id.bytes();
    if !octets.next().is_some_and(|first| first.is_ascii_lowercase())
        || !octets.all(|next| next.is_ascii_lowercase() || next.is_ascii_digit() || next == b'-')
    {
        return Err(DescriptorRefusal::LocalIdSyntax);
    }
    Ok(id)
}

fn operator_shape(items: &[DescriptorConfig<'_>]) -> Result<(), DescriptorRefusal> {
    let Some(token) = items.first() else {
        return Err(DescriptorRefusal::Shape);
    };
    let token = text(token)?;
    let (minimum, maximum) = match token {
        "true" | "false" => (1, 1),
        "all" | "or" => (1, usize::MAX),
        "not" | "present" | "bytes-empty" | "collection-empty" | "unique-alternative" | "composite-empty" => (2, 2),
        "iff" | "when" | "eq" | "lt" | "le" | "gt" | "ge" | "bit" | "extent-count" | "extent-length" | "each" | "some"
        | "for-type" | "some-over" | "check" => (3, 3),
        "bytes-bit" | "order" | "predicate" => (5, 5),
        "set" => (7, 7),
        "zip-equal" => (6, 6),
        "unique" => (4, 4),
        _ => return Err(DescriptorRefusal::Unsupported),
    };
    if items.len() < minimum || items.len() > maximum {
        return Err(DescriptorRefusal::Arity);
    }
    Ok(())
}

/// Inspect the fixed outer header, IDs and guarded operator spellings.
/// This preliminary pass does not accept a contract: CDDL extraction, alias
/// following and complete typed-operand validation belong to the joined pass.
// Justified: The selected-root preparation join will call this validator under alg:constraints:guide-package-requests.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "alg:constraints:guide-package-requests joins extracted literals to selected-root preparation"
    )
)]
pub(super) fn inspect_outer_descriptor(root: &DescriptorConfig<'_>) -> Result<(), DescriptorRefusal> {
    let parts = array(root)?;
    // The header is read before any edition-specific field: a reader that
    // cannot implement the named edition never judges its remaining shape.
    let (Some(identifier), Some(edition_field)) = (parts.first(), parts.get(1)) else {
        return Err(DescriptorRefusal::Header);
    };
    if text(identifier).map_err(|_| DescriptorRefusal::Header)? != VOCABULARY {
        return Err(DescriptorRefusal::Header);
    }
    let ConfigurationValue::Unsigned(edition) = edition_field.value else {
        return Err(DescriptorRefusal::Header);
    };
    if edition != 0 {
        return Err(DescriptorRefusal::Unsupported);
    }
    if !(parts.len() == 3 || parts.len() == 4) {
        return Err(DescriptorRefusal::Shape);
    }
    let obligations = array(&parts[parts.len() - 1])?;
    if obligations.len() < 2 || text(&obligations[0])? != "all" {
        return Err(DescriptorRefusal::Shape);
    }
    let mut seen: Vec<&str> = Vec::new();
    for check in &obligations[1..] {
        let fields = array(check)?;
        operator_shape(fields)?;
        if text(&fields[0])? != "check" {
            return Err(DescriptorRefusal::Shape);
        }
        let id = local_id(&fields[1])?;
        if seen.contains(&id) {
            return Err(DescriptorRefusal::DuplicateId);
        }
        seen.push(id);
        let mut pending = vec![&fields[2]];
        while let Some(node) = pending.pop() {
            let predicate = array(node)?;
            operator_shape(predicate)?;
            match text(&predicate[0])? {
                "all" | "or" => pending.extend(predicate[1..].iter().rev()),
                "not" => pending.push(&predicate[1]),
                "iff" | "when" => {
                    pending.push(&predicate[2]);
                    pending.push(&predicate[1]);
                }
                _ => {}
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use pn_cddl_serde::Span;

    use super::{ConfigurationValue as Value, DescriptorConfig, DescriptorRefusal, VOCABULARY, inspect_outer_descriptor};

    fn span() -> Span {
        Span {
            start: 0,
            end: 0,
            line: 1,
            column: 1,
        }
    }

    fn text(value: &'static str) -> DescriptorConfig<'static> {
        DescriptorConfig {
            span: span(),
            value: Value::Text(Cow::Borrowed(value)),
        }
    }

    fn array(items: Vec<DescriptorConfig<'static>>) -> DescriptorConfig<'static> {
        DescriptorConfig {
            span: span(),
            value: Value::Array(items),
        }
    }

    fn descriptor(predicate: DescriptorConfig<'static>) -> DescriptorConfig<'static> {
        array(vec![
            text(VOCABULARY),
            DescriptorConfig {
                span: span(),
                value: Value::Unsigned(0),
            },
            array(vec![text("all"), array(vec![text("check"), text("a"), predicate])]),
        ])
    }

    /// ´test:unit:validates-header-and-hidden-operator´
    #[test]
    fn validates_header_and_hidden_operator() {
        assert!(inspect_outer_descriptor(&descriptor(array(vec![text("true")]))).is_ok());
        assert_eq!(
            inspect_outer_descriptor(&descriptor(array(vec![
                text("when"),
                array(vec![text("false")]),
                array(vec![text("future")])
            ]))),
            Err(DescriptorRefusal::Unsupported),
        );
        let mut future_edition = descriptor(array(vec![text("true")]));
        if let Value::Array(ref mut items) = future_edition.value {
            items[1].value = Value::Unsigned(1);
        }
        assert_eq!(inspect_outer_descriptor(&future_edition), Err(DescriptorRefusal::Unsupported));
        // The edition is read before the shape: an unimplemented edition with
        // more fields than edition zero admits is still unsupported.
        if let Value::Array(ref mut items) = future_edition.value {
            items.push(text("later-field"));
            items.push(text("another-field"));
        }
        assert_eq!(inspect_outer_descriptor(&future_edition), Err(DescriptorRefusal::Unsupported));
        let mut text_edition = descriptor(array(vec![text("true")]));
        if let Value::Array(ref mut items) = text_edition.value {
            items[1] = text("0");
        }
        assert_eq!(inspect_outer_descriptor(&text_edition), Err(DescriptorRefusal::Header));
        let mut duplicate = descriptor(array(vec![text("true")]));
        if let Value::Array(ref mut items) = duplicate.value
            && let Value::Array(ref mut obligations) = items[2].value
        {
            obligations.push(array(vec![text("check"), text("a"), array(vec![text("false")])]));
        }
        assert_eq!(inspect_outer_descriptor(&duplicate), Err(DescriptorRefusal::DuplicateId));
    }
}

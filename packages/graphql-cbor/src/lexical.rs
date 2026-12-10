use crate::{Limits, Refusal, Resource};

fn number_token(bytes: &[u8], mut i: usize) -> Result<usize, Refusal> {
    if bytes[i] == b'-' {
        i += 1;
    }
    match bytes.get(i) {
        Some(b'0') => i += 1,
        Some(b'1'..=b'9') => {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
        }
        _ => return Err(Refusal::LexicalSyntax),
    }
    if bytes.get(i) == Some(&b'.') {
        i += 1;
        if !bytes.get(i).is_some_and(u8::is_ascii_digit) {
            return Err(Refusal::LexicalSyntax);
        }
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
    }
    if matches!(bytes.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(bytes.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        if !bytes.get(i).is_some_and(u8::is_ascii_digit) {
            return Err(Refusal::LexicalSyntax);
        }
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
    }
    Ok(i)
}

fn string_token(bytes: &[u8], mut i: usize) -> Result<usize, Refusal> {
    if bytes.get(i..i + 3) == Some(b"\"\"\"") {
        i += 3;
        while i + 2 < bytes.len() {
            if bytes.get(i..i + 4) == Some(b"\\\"\"\"") {
                i += 4;
                continue;
            }
            if bytes[i..i + 3] == *b"\"\"\"" {
                break;
            }
            i += 1;
        }
        if i + 2 >= bytes.len() {
            return Err(Refusal::LexicalSyntax);
        }
        return Ok(i + 3);
    }
    i += 1;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            if matches!(bytes.get(i + 1), Some(b'\r' | b'\n')) {
                return Err(Refusal::LexicalSyntax);
            }
            i = i.saturating_add(2);
        } else if bytes[i] == b'"' {
            return Ok(i + 1);
        } else if matches!(bytes[i], b'\r' | b'\n') {
            return Err(Refusal::LexicalSyntax);
        } else {
            i += 1;
        }
    }
    Err(Refusal::LexicalSyntax)
}

pub(crate) fn walk(source: &str, limits: &Limits) -> Result<usize, Refusal> {
    if source.len() > limits.source_bytes {
        return Err(Refusal::Limit(Resource::SourceBytes));
    }
    let bytes = source.as_bytes();
    let mut i = 0;
    let mut tokens = 0usize;
    let mut open = Vec::new();
    while i < bytes.len() {
        let byte = bytes[i];
        if matches!(byte, b'\t' | b' ' | b'\r' | b'\n' | b',') {
            i += 1;
            continue;
        }
        if bytes.get(i..i + 3) == Some(&[0xef, 0xbb, 0xbf]) {
            i += 3;
            continue;
        }
        if byte == b'#' {
            i += 1;
            while i < bytes.len() && !matches!(bytes[i], b'\r' | b'\n') {
                i += 1;
            }
            continue;
        }
        if matches!(byte, b')' | b']' | b'}') {
            let expected = match byte {
                b')' => b'(',
                b']' => b'[',
                _ => b'{',
            };
            if open.pop() != Some(expected) {
                return Err(Refusal::LexicalSyntax);
            }
            i += 1;
        } else if byte == b'"' {
            i = string_token(bytes, i)?;
        } else if byte.is_ascii_alphabetic() || byte == b'_' {
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
        } else if byte.is_ascii_digit() || byte == b'-' {
            i = number_token(bytes, i)?;
        } else if byte == b'.' && bytes.get(i..i + 3) == Some(b"...") {
            i += 3;
        } else if matches!(byte, b'!' | b'$' | b'&' | b'(' | b':' | b'=' | b'@' | b'[' | b'{' | b'|') {
            i += 1;
        } else {
            return Err(Refusal::LexicalSyntax);
        }
        // Every successful arm above consumes at least the current byte; a fault returns.
        tokens = tokens.checked_add(1).ok_or(Refusal::Limit(Resource::Tokens))?;
        if tokens > limits.tokens {
            return Err(Refusal::Limit(Resource::Tokens));
        }
        if matches!(byte, b'(' | b'[' | b'{') {
            if open.len() >= limits.source_nesting {
                return Err(Refusal::Limit(Resource::SourceNesting));
            }
            open.try_reserve(1).map_err(|_| Refusal::Allocation)?;
            open.push(byte);
        }
    }
    if !open.is_empty() {
        return Err(Refusal::LexicalSyntax);
    }
    Ok(tokens)
}

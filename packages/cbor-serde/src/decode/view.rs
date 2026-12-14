//! A validated root borrows bytes only after the existing canonical walk finishes.

use super::{CanonicalUsage, Head, Value, read_head, validated_item_end};
use crate::error::DecodeError;

/// Proof that one complete root has passed the canonical decoder.
#[derive(Clone, Copy, Debug)]
pub struct ValidatedView<'a> {
    bytes: &'a [u8],
}

impl<'a> ValidatedView<'a> {
    #[must_use]
    pub const fn bytes(self) -> &'a [u8] {
        self.bytes
    }

    pub fn root(self) -> Result<ItemCursor<'a>, DecodeError> {
        ItemCursor::at(self.bytes, 0)
    }
}

/// A borrowed item whose boundaries come from the canonical decoder.
#[derive(Clone, Copy, Debug)]
pub struct ItemCursor<'a> {
    input: &'a [u8],
    start: usize,
    end: usize,
}

impl<'a> ItemCursor<'a> {
    fn at(input: &'a [u8], start: usize) -> Result<Self, DecodeError> {
        let mut end = start;
        validated_item_end(input, &mut end)?;
        Ok(Self { input, start, end })
    }

    pub fn head(self) -> Result<Head, DecodeError> {
        let mut position = self.start;
        read_head(self.input, &mut position)
    }

    pub fn payload(self) -> Result<&'a [u8], DecodeError> {
        let mut position = self.start;
        let head = read_head(self.input, &mut position)?;
        if !matches!(head.major, 2 | 3) {
            return Err(DecodeError::IllFormed { offset: self.start });
        }
        // Justified: the validated item span contains the parsed payload cursor.
        #[expect(clippy::indexing_slicing, reason = "validated payload interval")]
        Ok(&self.input[position..self.end])
    }

    pub fn children(self) -> Result<ChildCursors<'a>, DecodeError> {
        let mut position = self.start;
        let head = read_head(self.input, &mut position)?;
        let remaining = match head.major {
            4 => head.argument,
            5 => head
                .argument
                .checked_mul(2)
                .ok_or(DecodeError::IllFormed { offset: self.start })?,
            6 => 1,
            _ => return Err(DecodeError::IllFormed { offset: self.start }),
        };
        Ok(ChildCursors {
            input: self.input,
            position,
            remaining,
        })
    }

    #[must_use]
    pub const fn range(self) -> (usize, usize) {
        (self.start, self.end)
    }

    /// Include every traversed item's bytes in the work charge.
    pub fn child_at(self, index: usize) -> Result<Option<(Self, usize)>, DecodeError> {
        let mut children = self.children()?;
        let mut scanned = 0usize;
        for position in 0..=index {
            let Some(child) = children.next() else { return Ok(None) };
            let child = child?;
            // Justified: a validated child ends after its starting byte.
            #[expect(clippy::arithmetic_side_effects, reason = "validated child extent")]
            let extent = child.end - child.start;
            scanned = scanned
                .checked_add(extent)
                .ok_or(DecodeError::IllFormed { offset: child.start })?;
            if position == index {
                return Ok(Some((child, scanned)));
            }
        }
        Ok(None)
    }
}

/// Children are discovered only as the membership walk asks for them.
#[derive(Debug)]
pub struct ChildCursors<'a> {
    input: &'a [u8],
    position: usize,
    remaining: u64,
}

impl<'a> Iterator for ChildCursors<'a> {
    type Item = Result<ItemCursor<'a>, DecodeError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        // Justified: the zero-remaining guard precedes this decrement.
        #[expect(clippy::arithmetic_side_effects, reason = "remaining is positive")]
        let next = self.remaining - 1;
        self.remaining = next;
        let item = ItemCursor::at(self.input, self.position);
        if let Ok(cursor) = item {
            self.position = cursor.end;
        }
        Some(item)
    }
}

/// Complete validation precedes construction of the view; callbacks grant no token.
pub fn validate_view<'a>(
    bytes: &'a [u8],
    allocation_limit: usize,
    usage: &mut CanonicalUsage,
) -> Result<ValidatedView<'a>, DecodeError> {
    Value::validate_canonical_bytes(bytes, allocation_limit, usage, |_| Ok(()), |_| {})?;
    Ok(ValidatedView { bytes })
}

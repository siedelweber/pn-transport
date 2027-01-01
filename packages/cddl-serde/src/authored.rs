//! Editable CDDL content (´[DESIGN-dec:cddl:source-and-rendering]´).
//!
//! Absent parameters or arguments omit the list. A present empty list still needs an element
//! (´[DESIGN-dec:cddl:schema-refinements]´).
//! The fields preserve the distinctions of (´[DESIGN-dec:cddl:model-distinctions]´).
//! An edit can leave a shape or spelling outside the grammar (´[DESIGN-dec:cddl:source-and-rendering]´).

/// Ordered Type1 values (´[DESIGN-sig:cddl:authored-nesting]´).
pub struct Type1List(Vec<Type1>);

impl Type1List {
    /// Takes the sequence.
    #[must_use]
    pub fn new(content: Vec<Type1>) -> Self {
        Self(content)
    }

    /// Lends the sequence.
    #[must_use]
    pub fn get(&self) -> &Vec<Type1> {
        &self.0
    }

    /// Lends the sequence for editing.
    #[must_use]
    pub fn get_mut(&mut self) -> &mut Vec<Type1> {
        &mut self.0
    }

    /// Gives back the sequence.
    #[must_use]
    pub fn into_inner(self) -> Vec<Type1> {
        self.0
    }
}

/// Ordered Choice values (´[DESIGN-sig:cddl:authored-nesting]´).
pub struct GroupChoices(Vec<Choice>);

impl GroupChoices {
    /// Takes the sequence.
    #[must_use]
    pub fn new(content: Vec<Choice>) -> Self {
        Self(content)
    }

    /// Lends the sequence.
    #[must_use]
    pub fn get(&self) -> &Vec<Choice> {
        &self.0
    }

    /// Lends the sequence for editing.
    #[must_use]
    pub fn get_mut(&mut self) -> &mut Vec<Choice> {
        &mut self.0
    }

    /// Gives back the sequence.
    #[must_use]
    pub fn into_inner(self) -> Vec<Choice> {
        self.0
    }
}

/// A document with its ordered rules and comments (´[DESIGN-sig:cddl:model-types]´).
pub struct Cddl {
    /// Rules in order.
    pub rules: Vec<Rule>,
    /// Comments in order.
    pub comments: Vec<Comment>,
}

/// A type fragment with its comments (´[DESIGN-sig:cddl:model-types]´).
pub struct TypeFragment {
    /// Type selected as the root.
    pub body: Type,
    /// Comments in order.
    pub comments: Vec<Comment>,
}

/// A group fragment with its comments (´[DESIGN-sig:cddl:model-types]´).
pub struct GroupFragment {
    /// Group selected as the root.
    pub body: Group,
    /// Comments in order.
    pub comments: Vec<Comment>,
}

/// A comment with its decimal atom boundary and body (´[DESIGN-sig:cddl:model-types]´).
#[derive(Debug)]
pub struct Comment {
    /// Decimal boundary before an atom or at the end.
    pub before: String,
    /// Text after the semicolon and before the line ending.
    pub body: String,
}

/// A type or group rule (´[DESIGN-sig:cddl:model-types]´).
pub enum Rule {
    /// A rule with a type body.
    TypeRule {
        /// Identifier spelling.
        name: String,
        /// Generic parameters in written order.
        params: Option<Vec<String>>,
        /// Assignment operator.
        assign: TypeAssign,
        /// The type to the right of the assignment.
        body: Type,
    },
    /// A rule with a group entry as its body.
    GroupRule {
        /// Identifier spelling.
        name: String,
        /// Generic parameters in written order.
        params: Option<Vec<String>>,
        /// Assignment operator.
        assign: GroupAssign,
        /// The group entry to the right of the assignment.
        body: Entry,
    },
}

/// Assignment of a type rule (´[DESIGN-sig:cddl:model-types]´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TypeAssign {
    /// Defines the rule with `=`.
    Set,
    /// Adds alternatives with `/=`.
    Extend,
}

/// Assignment of a group rule (´[DESIGN-sig:cddl:model-types]´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GroupAssign {
    /// Defines the rule with `=`.
    Set,
    /// Adds group choices with `//=`.
    Extend,
}

/// An ordered list of alternatives (´[DESIGN-sig:cddl:model-types]´).
pub struct Type {
    /// Alternatives separated by `/`.
    pub alternatives: Type1List,
}

/// A term with an optional range or control (´[DESIGN-sig:cddl:model-types]´).
pub struct Type1 {
    /// First term.
    pub term: Term,
    /// Optional range or control.
    pub tail: Option<Tail>,
}

/// The right side of a range or control (´[DESIGN-sig:cddl:model-types]´).
pub enum Tail {
    /// A range with operator `..` or `...`.
    Range {
        /// Whether the right endpoint is excluded.
        exclusive: bool,
        /// Right operand.
        right: Term,
    },
    /// A control operator and its operand.
    Control {
        /// Control operator name.
        name: String,
        /// Right operand.
        right: Term,
    },
}

/// A type term (´[DESIGN-sig:cddl:model-types]´).
pub enum Term {
    /// A literal used directly as a type.
    Literal {
        /// Literal used as the term.
        value: Literal,
    },
    /// A reference by name to a type or group.
    Name {
        /// Identifier spelling.
        name: String,
        /// Actual arguments in written order.
        args: Option<Type1List>,
    },
    /// A type inside parentheses.
    Parenthesized {
        /// Type between parentheses.
        body: Type,
    },
    /// A group inside braces.
    Map {
        /// Members of the map.
        body: Group,
    },
    /// A group inside square brackets.
    Array {
        /// Elements of the array.
        body: Group,
    },
    /// A reference with `~` that removes a tag or unwraps a group.
    Unwrap {
        /// Identifier spelling.
        name: String,
        /// Actual arguments in written order.
        args: Option<Type1List>,
    },
    /// A group turned into a type with `&(...)`.
    Enumerated {
        /// Group whose entries supply alternatives.
        body: Group,
    },
    /// A named group turned into a type with `&`.
    EnumeratedName {
        /// Identifier spelling.
        name: String,
        /// Actual arguments in written order.
        args: Option<Type1List>,
    },
    /// A tag constraint introduced by `#6`.
    Tagged {
        /// Optional tag number spelling.
        number: Option<String>,
        /// Type of the tagged item.
        body: Type,
    },
    /// A major type introduced by `#` and a digit.
    Major {
        /// Major type digit.
        major: String,
        /// Optional argument spelling.
        argument: Option<String>,
    },
    /// Any data item (`#`).
    Any,
}

/// An ordered list of group choices (´[DESIGN-sig:cddl:model-types]´).
pub struct Group {
    /// Choices separated by `//`.
    pub choices: GroupChoices,
}

/// A sequence of group entries with their punctuation (´[DESIGN-sig:cddl:model-types]´).
pub struct Choice {
    /// Entries in order.
    pub items: Vec<Item>,
}

/// An entry with its following comma flag (´[DESIGN-sig:cddl:model-types]´).
pub struct Item {
    /// Group entry.
    pub entry: Entry,
    /// Whether a comma follows.
    pub comma: bool,
}

/// A group entry (´[DESIGN-sig:cddl:model-types]´).
pub enum Entry {
    /// A member with a type and an optional key.
    Value {
        /// Optional occurrence indicator.
        occur: Option<Occurrence>,
        /// Optional member key.
        key: Option<Key>,
        /// Type of the member.
        value: Type,
    },
    /// A parenthesized group entry.
    Nested {
        /// Optional occurrence indicator.
        occur: Option<Occurrence>,
        /// Group inside the parentheses.
        body: Group,
    },
}

/// A member key (´[DESIGN-sig:cddl:model-types]´).
pub enum Key {
    /// A type that constrains the member key before `=>`.
    Arrow {
        /// Expression to the left of the arrow.
        value: Type1,
        /// Whether `^` precedes the arrow.
        cut: bool,
    },
    /// An identifier followed by a colon.
    Bare {
        /// Identifier spelling.
        name: String,
    },
    /// A literal followed by a colon.
    Literal {
        /// Literal before the colon.
        value: Literal,
    },
}

/// An occurrence indicator (´[DESIGN-sig:cddl:model-types]´).
#[derive(Debug)]
pub enum Occurrence {
    /// Repetition with `*` and optional bounds. Two absent bounds spell `*`.
    Repeat {
        /// Lower bound before `*`, with zero implied when absent.
        lower: Option<String>,
        /// Upper bound after `*`, with no ceiling when absent.
        upper: Option<String>,
    },
    /// At least one occurrence (`+`).
    OneOrMore,
    /// Zero or one occurrence (`?`).
    Optional,
}

/// A literal with its complete spelling (´[DESIGN-sig:cddl:model-types]´).
#[derive(Debug)]
pub enum Literal {
    /// A whole number in its written radix.
    Integer {
        /// Complete lexical spelling.
        spelling: String,
    },
    /// A floating literal before interpretation.
    Float {
        /// Complete lexical spelling.
        spelling: String,
    },
    /// A double-quoted string with its escapes.
    Text {
        /// Complete lexical spelling.
        spelling: String,
    },
    /// A byte string with its qualifier when present.
    Bytes {
        /// Complete lexical spelling.
        spelling: String,
    },
}

// Formatting must keep stack use bounded even for deeply nested syntax (´[DESIGN-dec:compatibility:public-offered-traits]´).
macro_rules! nested_debug {
    ($($node:ty),+ $(,)?) => {
        $(
            impl core::fmt::Debug for $node {
                fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                    crate::unwritten((self, formatter))
                }
            }
        )+
    };
}

nested_debug!(
    Type1List,
    GroupChoices,
    Cddl,
    TypeFragment,
    GroupFragment,
    Rule,
    Type,
    Type1,
    Tail,
    Term,
    Group,
    Choice,
    Item,
    Entry,
    Key,
);

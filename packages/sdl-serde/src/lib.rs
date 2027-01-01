//! SDL syntax for GraphQL October 2021 (´[DESIGN-dec:sdlserde:language-selection]´).
//!
//! An author can change the content of an authored root. A finished root
//! keeps its content until its owner gives it up (´[DESIGN-dec:sdlserde:finished-model-change]´).
//!
//! A finished document lends its definitions (´[DESIGN-sig:sdlserde:finished-reading]´).
//!
//! ```no_run
//! use pn_sdl_serde::{Document, authored};
//! fn edit(document: Document) -> authored::Document {
//!     let count = document.definitions().len();
//!     let mut draft = document.into_authored();
//!     assert_eq!(draft.definitions.len(), count);
//!     draft.definitions.clear();
//!     draft
//! }
//! ```
//!
//! ```compile_fail,E0616
//! use pn_sdl_serde::Document;
//! fn change(mut document: Document) {
//!     document.definitions.clear();
//! }
//! ```
//!
//! ```no_run
//! use pn_sdl_serde::authored::{Definition, Document};
//! fn replace(document: &mut Document, other: Definition) {
//!     document.definitions[0] = other;
//! }
//! ```
//!
//! ```compile_fail,E0594
//! use pn_sdl_serde::{Definition, Document};
//! fn replace(document: &Document, other: Definition) {
//!     document.definitions()[0] = other;
//! }
//! ```
//!
//! An author can assemble a document from definitions (´[DESIGN-sig:sdlserde:model-types]´).
//! A finished document keeps its fields private (´[DESIGN-sig:sdlserde:finished-reading]´).
//!
//! ```
//! use pn_sdl_serde::authored::{Definition, Document};
//! let definitions = Vec::<Definition>::new();
//! let document = Document { definitions };
//! assert!(document.definitions.is_empty());
//! ```
//!
//! ```compile_fail,E0451
//! use pn_sdl_serde::{Definition, Document};
//! let definitions = Vec::<Definition>::new();
//! let document = Document { definitions };
//! ```
//!
//! A loan ends before the holder gives up a finished root (´[DESIGN-dec:sdlserde:finished-model-change]´).
//!
//! ```no_run
//! use pn_sdl_serde::{ConstValue, authored};
//! fn edit(value: ConstValue) -> authored::ConstValue {
//!     let _seen = matches!(value.view(), pn_sdl_serde::ConstView::Null);
//!     value.into_authored()
//! }
//! ```
//!
//! ```compile_fail,E0507
//! use pn_sdl_serde::{ConstValue, authored};
//! fn change(value: &ConstValue) -> authored::ConstValue {
//!     value.into_authored()
//! }
//! ```
//!
//! ```compile_fail,E0505
//! use pn_sdl_serde::ConstValue;
//! fn change(value: ConstValue) {
//!     let view = value.view();
//!     let _draft = value.into_authored();
//!     let _seen = matches!(view, pn_sdl_serde::ConstView::Null);
//! }
//! ```

// The formatter must bound output linearly for every formatting option and
// keep stack use independent of depth. Alternate formatting must avoid
// indentation by level where the type permits unbounded nesting
// (´[DESIGN-dec:compatibility:public-offered-traits]´).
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

pub mod authored;
mod constant;
mod model;

pub use constant::{ConstItems, ConstMembers, ConstValue, ConstView};
pub use model::{
    Argument, Definition, DefinitionChoice, Directive, DirectiveDefinition, Document, EnumDefinition, EnumExtension, EnumMember,
    Field, InputObjectDefinition, InputObjectExtension, InputValue, InterfaceDefinition, InterfaceExtension, ListType, Location,
    Name, Named, NonNull, ObjectDefinition, ObjectExtension, Operation, RootMapping, ScalarDefinition, ScalarExtension,
    SchemaDefinition, SchemaExtension, TypeChoice, TypeReference, UnionDefinition, UnionExtension,
};

// Justified: Only signatures awaiting their bodies call this function.
#[expect(clippy::unimplemented, reason = "The syntax operations await their bodies")]
fn unwritten<T>(_operands: T) -> ! {
    unimplemented!()
}

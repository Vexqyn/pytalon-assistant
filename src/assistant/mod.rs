//! The assistant body: matching, validators, intents and behaviour.

pub mod behavior;
pub mod intent;
pub mod matching;
pub mod text;
pub mod validators;

// Compatibility re-exports, mirroring the old `validators.py` shim.
pub use validators::{
    get_global_examples_valid_input, get_global_menu_choice, get_global_valid_input,
};

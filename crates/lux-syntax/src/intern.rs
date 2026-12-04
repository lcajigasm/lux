//! Capture names interned once per process, so a token carries a
//! `&'static str` instead of allocating a `String` per capture (TODO B-01).
//!
//! The set is bounded: it only ever holds the capture names of the compiled
//! highlight queries (a few hundred strings across every grammar), so the
//! leaked memory does not grow with documents or edits.

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock, PoisonError};

/// The interned copy of `name`; equal names return the same pointer.
pub(crate) fn intern(name: &str) -> &'static str {
    static NAMES: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let mut names = NAMES
        .get_or_init(|| Mutex::new(HashSet::new()))
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    if let Some(&existing) = names.get(name) {
        return existing;
    }
    let leaked: &'static str = Box::leak(name.to_owned().into_boxed_str());
    names.insert(leaked);
    leaked
}

/// Every capture name of `query`, interned, indexed by capture index.
pub(crate) fn capture_kinds(query: &tree_sitter::Query) -> Vec<&'static str> {
    query
        .capture_names()
        .iter()
        .map(|name| intern(name))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::intern;

    #[test]
    fn equal_names_share_one_allocation() {
        let a = intern("keyword");
        let b = intern(&String::from("keyword"));
        assert!(std::ptr::eq(a, b));
        assert_ne!(intern("string"), a);
    }
}

//! `experimental.*` flags (golden rule #1): partial work ships behind a
//! flag that is off by default, and the UI hides everything it gates while
//! the flag is off. Every flag here is listed in `docs/STATUS.md`.

use serde_json::Value;

/// One experimental flag: a boolean setting, `false` unless the user sets it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExperimentalFlag {
    pub key: &'static str,
    /// Command ids starting with this prefix exist only while the flag is on.
    pub command_prefix: &'static str,
    pub description: &'static str,
}

pub const PLUGINS: ExperimentalFlag = ExperimentalFlag {
    key: "experimental.plugins",
    command_prefix: "plugin.",
    description: "Local WASM plugins with a permission-gated document line count.",
};

pub const FLAGS: &[ExperimentalFlag] = &[
    PLUGINS,
    ExperimentalFlag {
        key: "experimental.editableExcerpts",
        command_prefix: "search.excerpts.",
        description: "Edit matching lines in Find in Files with F2.",
    },
    ExperimentalFlag {
        key: "experimental.workspaceEdits",
        command_prefix: "workspaceEdit.",
        description: "Review and apply language server edits to unsaved tabs.",
    },
    ExperimentalFlag {
        key: "experimental.bidirectional",
        command_prefix: "locale.bidirectional.",
        description: "Enable mixed-direction editor selections and hit testing.",
    },
    ExperimentalFlag {
        key: "experimental.spanishUI",
        command_prefix: "locale.spanishUI.",
        description: "Use Spanish labels where translations are available.",
    },
    ExperimentalFlag {
        key: "experimental.signatureHelp",
        command_prefix: "lsp.signature.",
        description: "Show the active signature and argument at the caret.",
    },
    ExperimentalFlag {
        key: "experimental.inlayHints",
        command_prefix: "lsp.hints.",
        description: "Show language server hints beside visible source lines.",
    },
    ExperimentalFlag {
        key: "experimental.semanticTokens",
        command_prefix: "lsp.semantic.",
        description: "Apply language server token colors over syntax highlighting.",
    },
];

/// The flags set to `true` in resolved settings.
pub fn enabled(resolved: &Value) -> Vec<&'static str> {
    FLAGS
        .iter()
        .filter(|flag| resolved[flag.key].as_bool() == Some(true))
        .map(|flag| flag.key)
        .collect()
}

/// The flag a command needs, if any.
pub fn flag_for_command(command_id: &str) -> Option<&'static ExperimentalFlag> {
    FLAGS
        .iter()
        .find(|flag| command_id.starts_with(flag.command_prefix))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn flags_are_off_unless_set_to_true() {
        assert!(enabled(&json!({})).is_empty());
        assert!(enabled(&json!({"experimental.plugins": "yes"})).is_empty());
        assert_eq!(
            enabled(&json!({"experimental.plugins": true})),
            vec!["experimental.plugins"]
        );
    }

    #[test]
    fn plugin_commands_need_the_plugins_flag() {
        assert_eq!(flag_for_command("plugin.run_echo"), Some(&PLUGINS));
        assert_eq!(flag_for_command("file.save"), None);
    }

    #[test]
    fn every_flag_is_in_the_schema_as_a_boolean() {
        for flag in FLAGS {
            let schema = crate::schema::find(flag.key).expect(flag.key);
            assert_eq!(schema.kind, crate::schema::PropertyKind::Boolean);
        }
    }
}

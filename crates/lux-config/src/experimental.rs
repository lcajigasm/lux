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
    description: "WASM plugin commands. The host exposes no editor API yet, \
                  so a plugin can only return a number.",
};

pub const FLAGS: &[ExperimentalFlag] = &[PLUGINS];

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

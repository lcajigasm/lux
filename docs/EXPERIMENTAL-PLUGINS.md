# Local commands and the editor interface

Set `"experimental.plugins": true` in your user settings. Run **Plugin:
Install Sample Plugins** in the palette, then **Plugin: Count Document Lines**.
Press Escape to deny access. Repeat and press Enter to allow this invocation.
The result appears in the status message. Test with two lines, then add a
third line and run again. The count includes a final empty line.

**Disable Line Count** creates a marker in its installed directory. **Enable
Line Count** removes the marker. **Remove Line Count** moves that sample into
a recovery directory below `~/.lux/plugins/.removed/`. Installing the samples
again leaves existing plugin folders alone. Turning off the experimental flag
hides plugin commands and blocks dispatch from shortcuts.

## Compatibility

The [WIT world](../crates/lux-plugin/wit/editor.wit) names the import
`lux:editor/document@1.0.0`. The [sample](../crates/lux-plugin/examples/line-count/)
uses a single file-read declaration for the line-count snapshot. It receives
an unsigned integer. Paths, raw document text, file writes, networking,
processes and WASI are unavailable through this interface. The host checks
the manifest before allowing the import. Components with no imports and
a numeric `run` result continue to work.

The desktop host enforces one million fuel units, one linear memory up to
4 MiB and an 8 MiB component file limit. Fuel bounds guest execution.
Compilation time and host scheduling vary. The desktop palette currently
manages the bundled examples only.

## Verification

Run `cargo test -p lux-plugin` for component linkage, permission denial,
memory limits and fuel exhaustion. Run `cargo test -p lux --bin lux plugin`
for disabled command dispatch, sample installation, one-shot consent and
the disable, enable and removal lifecycle.

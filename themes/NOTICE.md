# Monokai theme notice

The other bundled themes, their sources, and their MIT terms are listed in
`docs/THEMES.md`.

`Monokai.sublime-color-scheme` is Lux's modernized Monokai theme (ADR 0025),
an OKLCH-balanced, WCAG AA-checked adaptation inspired by the MIT-licensed
Visual Studio Code extension `extensions/theme-monokai`:

- Source: <https://github.com/microsoft/vscode/tree/main/extensions/theme-monokai>
- File consulted: `themes/monokai-color-theme.json`
- Copyright (c) Microsoft Corporation
- License: MIT (see below)

Chrome surfaces around the editor come from `lux_ui::theme::derived_chrome`
(ADR 0024 / ADR 0025). The modernized palette uses warm obsidian-olive
`#22231E` for the canvas, `#F4F3EC` for primary text, `#E89B4C` for the UI
accent, `#44453B` for selection, `#2A2B24` for the current-line highlight,
and harmonized token hues (`comment` `#827E6C`, `keyword` `#F67B97`,
`string` `#E0D578`, `number` `#C2A0FA`, `type` `#70D6E8`, `function`
`#A6DC4E`, `parameter` `#F2A452`, `punctuation` `#928F7E`).

Rules use Lux's short scope names (`comment`, `keyword`, `string`, …) so
the highlighter hits them directly. A `.sublime-color-scheme` dropped in
the user config `themes/` directory is loaded the same way. TextMate
scopes such as `entity.name.function` are mapped onto those short names.

Monokai Pro is proprietary and is not included. The 2006 `Monokai.tmTheme`
has no license that allows redistribution, so it is not vendored.

## MIT License

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

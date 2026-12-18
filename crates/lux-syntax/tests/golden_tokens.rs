//! Golden token tests: each language's highlight query is run over a fixture
//! file and the resulting token dump is compared against a checked-in
//! golden file. A grammar that compiles but was never run through this test
//! is not verified (see `.claude/skills/add-tree-sitter-grammar/SKILL.md`).
//!
//! Set `LUX_SYNTAX_BLESS=1` to (re)write the golden file from the actual
//! output instead of asserting against it.

use lux_syntax::{Document, LanguageId, Token};

fn dump(tokens: &[Token]) -> String {
    tokens
        .iter()
        .map(|t| format!("{}..{} {}\n", t.start_byte, t.end_byte, t.kind))
        .collect()
}

fn check(language: LanguageId, fixture: &str) {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let fixture_path = format!("{manifest_dir}/tests/fixtures/{fixture}");
    let golden_path = format!("{fixture_path}.tokens");

    let source = std::fs::read_to_string(&fixture_path)
        .unwrap_or_else(|e| panic!("reading fixture {fixture_path}: {e}"));
    let mut doc = Document::new(language);
    doc.set_text(&source);
    let actual = dump(&doc.highlight(&source));
    assert!(
        !actual.is_empty(),
        "fixture must exercise at least one capture"
    );

    if std::env::var("LUX_SYNTAX_BLESS").is_ok() {
        std::fs::write(&golden_path, &actual)
            .unwrap_or_else(|e| panic!("writing golden {golden_path}: {e}"));
        return;
    }

    let expected = std::fs::read_to_string(&golden_path).unwrap_or_else(|e| {
        panic!("reading golden {golden_path}: {e} (run with LUX_SYNTAX_BLESS=1 to create it)")
    });
    assert_eq!(actual, expected, "golden token mismatch for {fixture}");
}

mod highlight {
    use super::*;

    #[test]
    fn rust() {
        check(LanguageId::Rust, "rust/sample.rs");
    }

    #[test]
    fn typescript() {
        check(LanguageId::TypeScript, "typescript/sample.ts");
    }

    #[test]
    fn tsx() {
        check(LanguageId::Tsx, "tsx/sample.tsx");
    }

    #[test]
    fn javascript() {
        check(LanguageId::JavaScript, "javascript/sample.js");
    }

    #[test]
    fn python() {
        check(LanguageId::Python, "python/sample.py");
    }

    #[test]
    fn go() {
        check(LanguageId::Go, "go/sample.go");
    }

    #[test]
    fn c() {
        check(LanguageId::C, "c/sample.c");
    }

    #[test]
    fn cpp() {
        check(LanguageId::Cpp, "cpp/sample.cpp");
    }

    #[test]
    fn java() {
        check(LanguageId::Java, "java/sample.java");
    }

    #[test]
    fn kotlin() {
        check(LanguageId::Kotlin, "kotlin/sample.kt");
    }

    #[test]
    fn swift() {
        check(LanguageId::Swift, "swift/sample.swift");
    }

    #[test]
    fn html() {
        check(LanguageId::Html, "html/sample.html");
    }

    #[test]
    fn css() {
        check(LanguageId::Css, "css/sample.css");
    }

    #[test]
    fn json() {
        check(LanguageId::Json, "json/sample.json");
    }

    #[test]
    fn yaml() {
        check(LanguageId::Yaml, "yaml/sample.yaml");
    }

    #[test]
    fn markdown() {
        check(LanguageId::Markdown, "markdown/sample.md");
    }

    #[test]
    fn bash() {
        check(LanguageId::Bash, "bash/sample.sh");
    }

    #[test]
    fn toml() {
        check(LanguageId::Toml, "toml/sample.toml");
    }

    #[test]
    fn php() {
        check(LanguageId::Php, "php/sample.php");
    }

    #[test]
    fn ruby() {
        check(LanguageId::Ruby, "ruby/sample.rb");
    }

    #[test]
    fn sql() {
        check(LanguageId::Sql, "sql/sample.sql");
    }

    #[test]
    fn xml() {
        check(LanguageId::Xml, "xml/sample.xml");
    }

    #[test]
    fn dockerfile() {
        check(LanguageId::Dockerfile, "dockerfile/sample.dockerfile");
    }

    #[test]
    fn make() {
        check(LanguageId::Make, "make/sample.mk");
    }

    #[test]
    fn lua() {
        check(LanguageId::Lua, "lua/sample.lua");
    }

    #[test]
    fn c_sharp() {
        check(LanguageId::CSharp, "c_sharp/sample.cs");
    }

    #[test]
    fn diff() {
        check(LanguageId::Diff, "diff/sample.diff");
    }
}

mod additional {
    use super::*;
    #[test]
    fn zig() {
        check(LanguageId::Zig, "zig/sample.zig");
    }
    #[test]
    fn graphql() {
        check(LanguageId::Graphql, "graphql/sample.graphql");
    }
    #[test]
    fn ini() {
        check(LanguageId::Ini, "ini/sample.ini");
    }
    #[test]
    fn proto() {
        check(LanguageId::Proto, "proto/sample.proto");
    }
    #[test]
    fn hcl() {
        check(LanguageId::Hcl, "hcl/sample.tf");
    }
    #[test]
    fn nix() {
        check(LanguageId::Nix, "nix/sample.nix");
    }
    #[test]
    fn cmake() {
        check(LanguageId::Cmake, "cmake/sample.cmake");
    }
    #[test]
    fn gitignore() {
        check(LanguageId::Gitignore, "gitignore/sample.gitignore");
    }
    #[test]
    fn scss() {
        check(LanguageId::Scss, "scss/sample.scss");
    }
    #[test]
    fn prisma() {
        check(LanguageId::Prisma, "prisma/sample.prisma");
    }
    #[test]
    fn fish() {
        check(LanguageId::Fish, "fish/sample.fish");
    }
    #[test]
    fn scheme() {
        check(LanguageId::Scheme, "scheme/sample.scm");
    }
    #[test]
    fn clojure() {
        check(LanguageId::Clojure, "clojure/sample.clj");
    }
    #[test]
    fn regex() {
        check(LanguageId::Regex, "regex/sample.regex");
    }
    #[test]
    fn erlang() {
        check(LanguageId::Erlang, "erlang/sample.erl");
    }
    #[test]
    fn gleam() {
        check(LanguageId::Gleam, "gleam/sample.gleam");
    }
    #[test]
    fn r() {
        check(LanguageId::R, "r/sample.r");
    }
    #[test]
    fn elixir() {
        check(LanguageId::Elixir, "elixir/sample.ex");
    }
    #[test]
    fn scala() {
        check(LanguageId::Scala, "scala/sample.scala");
    }
    #[test]
    fn dart() {
        check(LanguageId::Dart, "dart/sample.dart");
    }
    #[test]
    fn julia() {
        check(LanguageId::Julia, "julia/sample.jl");
    }
    #[test]
    fn haskell() {
        check(LanguageId::Haskell, "haskell/sample.hs");
    }
    #[test]
    fn ocaml() {
        check(LanguageId::Ocaml, "ocaml/sample.ml");
    }
    #[test]
    fn commonlisp() {
        check(LanguageId::CommonLisp, "commonlisp/sample.lisp");
    }
}

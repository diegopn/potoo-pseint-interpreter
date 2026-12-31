# PSeInt — Architecture Blueprint

## Purpose and scope

Parses and checks PSeInt programs, then executes blocks and expressions through a runtime engine and host interface. This document describes the current local implementation and the boundaries future changes should preserve. The interpreter remains an independent Rust crate; IDE adapters and cross-interpreter orchestration belong outside this repository.

- Package: `potoo-pseint-interpreter` `0.7.0`
- License: `GPL-3.0-or-later`
- Repository: https://github.com/diegopn/potoo-pseint-interpreter
- Executable target(s):
- `potoo-pseint`

## Runtime lifecycle

```text
source → lexer/parser → AST → analysis/check → runtime engine → Host input/output and variables
```

The command-line binary is an adapter: it parses arguments, reads source and options, constructs or selects the host, invokes the library API, and maps diagnostics or runtime failures to process output and exit status. Keep language semantics in the library rather than duplicating them in the CLI.

## Architectural boundaries

- **Syntax:** owns source text scanning, tokens, spans, grammar rules and AST construction. Parser diagnostics should retain source locations.
- **Analysis:** where present, validates names, types, declarations, purity, profiles or other static constraints before execution. It should not perform runtime I/O.
- **Runtime:** owns interpreter state, evaluation order, scope/storage, control flow and built-in dispatch. Keep host effects behind the existing host or I/O interfaces.
- **Language model:** AST, runtime values, types, diagnostics, source locations and domain state are the contracts between phases.
- **CLI:** owns filesystem/terminal integration, argument parsing and process exit behavior. It should call the public library API.

## Source map

The paths below are the current Rust source inventory. Responsibility is grouped by directory and should follow the module name; update this map when modules move or new execution phases are introduced.

- `src/analysis/check.rs`
- `src/analysis/mod.rs`
- `src/bin/potoo-pseint.rs`
- `src/lib.rs`
- `src/runtime/builtins.rs`
- `src/runtime/engine/addresses.rs`
- `src/runtime/engine/calls.rs`
- `src/runtime/engine/execution.rs`
- `src/runtime/engine/expressions.rs`
- `src/runtime/engine/io.rs`
- `src/runtime/engine/mod.rs`
- `src/runtime/engine/numbers.rs`
- `src/runtime/engine/operators.rs`
- `src/runtime/engine/types.rs`
- `src/runtime/engine/values.rs`
- `src/runtime/mod.rs`
- `src/syntax/ast.rs`
- `src/syntax/lexer.rs`
- `src/syntax/mod.rs`
- `src/syntax/parser.rs`

## Public API and host boundary

The library surface and its host traits are defined in `src/lib.rs` and the modules it re-exports. Prefer the existing parse/check/execute entry points and host abstractions when embedding the interpreter. Host implementations may provide input, output, files, graphics, time, randomness, modules or other services only where the current API exposes them. Avoid global process state and keep host effects observable and testable.

## Numeric literals

The default PSeInt 20220506 profile rejects scientific notation in source literals. The lexer reports a diagnostic for forms such as `1e2` and `1e-2`. Use `100`, `0.01`, or an expression such as `10^2`. Text conversion and input have separate reference rules and must not inherit the literal rule.

## Diagnostics and failure behavior

- Syntax and analysis errors should identify the relevant source span or location where the current model supports it.
- Runtime errors should preserve the interpreter's established diagnostic type and exit behavior.
- Do not silently convert a language error into successful output; keep CLI formatting separate from diagnostic construction.
- When changing evaluation order, scope rules, built-ins or host calls, add a focused regression test for the observable behavior.

## Tests and verification

The integration-test files currently present are:

- `tests/cli.rs`
- `tests/conformance.rs`
- `tests/host_allocations.rs`
- `tests/runtime.rs`
- `tests/step_inspection.rs`
- `tests/workflows.rs`

Use unit tests for local helpers and integration tests for language-visible behavior. CLI tests should cover argument handling, input/output and exit codes. Conformance tests should capture documented language semantics; performance tests should measure behavior without fragile wall-clock assertions. Before merging a structural change, run `cargo fmt --all -- --check` and `cargo test --locked --offline` from this crate root.

## Extension and change guide

1. Add or change tokens and grammar in the syntax modules; keep AST construction and source spans consistent.
2. Add static rules to the analysis phase when they can be checked without executing the program.
3. Add runtime semantics in the narrowest existing evaluator, statement, call or built-in module.
4. Add host capabilities only through the existing trait/interface; keep the CLI as one concrete adapter.
5. Add tests for the new syntax, semantic rule, runtime result, diagnostics and host effects as applicable.
6. Update the README's supported-language claims and this blueprint when externally visible behavior or architecture changes.

## Invariants to preserve

- Preserve the language behavior already covered by the test suite, including evaluation order, scope, numeric rules, input/output and diagnostics.
- Keep parser, analyzer, runtime and CLI responsibilities distinct.
- Keep the crate independently buildable with its declared dependencies; do not add a dependency for work already handled by the standard library without measured need.
- Keep resource-heavy or nondeterministic host effects behind explicit interfaces and keep tests deterministic.

## Signed operands after binary operators

Potoo requires parentheses around a unary sign immediately following a binary expression operator. For example, use `3 + (-2)` in place of `3 + -2`. A sign at the start of an expression, including an assignment value or a function argument, remains valid where the language supports it. Languages without expression grouping can use a separate variable for the signed value.

This is a Potoo policy where the original reference permits the unparenthesized form. Each interpreter owns its validation and diagnostic.

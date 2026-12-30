# PSeInt reference coverage

This crate targets PSeInt version 20220506 with the `<predeterminado>` profile. It does not claim compatibility with other configurable profiles or every release-specific option. This matrix maps the selected reference profile to the implementation and regression tests. The recorded cases below cover specific differences found during the audit.

| Reference area | Implemented profile | Boundary or validation status |
| --- | --- | --- |
| Profile and syntax settings | Default keywords, declarations, operators, literals, comments, and program structure from the pinned 20220506 settings and bundled help | Other profile files and configuration choices are outside this crate's target. |
| Values and declarations | Scalar values, typed declarations, inference, conversions, arithmetic, comparison, and colloquial comparison operators | Unicode text positions count Unicode scalar values; combining sequences and supplementary characters can differ from legacy builds. |
| Arrays and subprograms | Indexed arrays, bounds checks, value/reference parameters, array passage, local variables, procedures, functions, and recursion | Active nesting is bounded at 64 as a runtime-safety policy. |
| Control flow | Conditional branches, selection, loops, and documented loop execution rules | Covered by tests/conformance.rs and tests/runtime.rs; the whole original configurable language is not claimed. |
| Input, output, and standard functions | Leer, Escribir, text/numeric helpers, math functions, deterministic seeded randomness, and host-mediated wait/clear operations | Seeded random draws use the Linux libc sequence across hosts; another original C runtime may produce different sequences. |
| CLI and diagnostics | UTF-8 source and input, ISO-8859-1 fallback, source coordinates, check-only mode, supplied input values, and seeded runs | CLI prompts/status messages are runner behavior, not language semantics. |

## Recorded reference cases

`tests/reference_cases.rs` records 25 small programs for D01–D04 and E01–E02. The expected output and error codes come from PSeInt 20220506, the `<predeterminado>` profile, and Linux x86_64. The executable was built from [revision 5ee1dc260181191e1cfa83fe02726f6812f6481c](https://sourceforge.net/p/pseint/code/ci/5ee1dc260181191e1cfa83fe02726f6812f6481c/tree/pseint/). The replay uses `--nouser --noinput --rawerrors --seed=1` and supplies `--input` for read cases.

Normal tests use the recorded results without installing PSeInt. To verify the recordings against the pinned executable, run

```sh
PSEINT_REFERENCE=/path/to/pseint cargo test --locked --test reference_cases replay_pinned_reference -- --ignored
```

E01 scientific literals are rejected as in the reference. E02 rejects a signed operand immediately after a binary operator, as in the reference. Parenthesized signed operands remain valid. Error messages and exit codes differ between the two interpreters. The cases compare local diagnostic content and line numbers with the recorded reference classification.

## Sources

- [PSeInt pseudocode reference](https://pseint.sourceforge.net/index.php?page=pseudocodigo.php)
- [PSeInt features and language profiles](https://pseint.sourceforge.net/index.php?page=features.php)
- [Pinned default profile settings](https://sourceforge.net/p/pseint/code/ci/5ee1dc260181191e1cfa83fe02726f6812f6481c/tree/pseint/LangSettings.cpp)
- [Bundled language help for version 20220506](https://sourceforge.net/p/pseint/code/ci/5ee1dc260181191e1cfa83fe02726f6812f6481c/tree/bin/help/)
- [Existing conformance tests](tests/conformance.rs)


Official CI and release builds target Linux x86_64 and Windows x86_64. macOS is no longer supported. Any macOS archives or instructions below refer to historical releases only.
<p align="center">
  <img src="https://diegopn.github.io/potoo-site/src/assets/images/language-interpreter-icon.svg?v=1c651ca7" alt="Potoo IDE language interpreter icon" width="120" />
</p>

<h1 align="center">PSeInt Interpreter</h1>

<p align="center">An independent Rust interpreter library and CLI for the PSeInt pseudolanguage.</p>

<p align="center">
  <a href="https://github.com/diegopn/potoo-pseint-interpreter/releases/latest">Download</a> ·
  <a href="https://diegopn.github.io/potoo-site/">Website</a> ·
  <a href="https://diegopn.github.io/potoo-site/manual/pseint/">User manual</a>
</p>

<p align="center">
  <a href="https://www.rust-lang.org/"><img alt="Rust" src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white"></a>
  <a href="https://doc.rust-lang.org/cargo/"><img alt="Cargo" src="https://img.shields.io/badge/Cargo-DEA584?style=for-the-badge&logo=rust&logoColor=white"></a>
  <img alt="Rust library" src="https://img.shields.io/badge/Rust_library-4A86CF?style=for-the-badge">
  <img alt="CLI" src="https://img.shields.io/badge/CLI-6A4C93?style=for-the-badge">
</p>

Practice Spanish algorithm pseudocode with the pinned PSeInt default profile.

**Key features**

- Interpret the original 20220506 syntax and the documented default profile.
- Use typed and inferred values, expressions, arrays, and bounds checks.
- Write conditionals, loops, procedures, functions, and recursive calls.
- Use text and math helpers, seeded randomness, and host-mediated waits.
- Run UTF-8 source, check-only mode, supplied input, and source-coordinate diagnostics.


PSeInt is a pseudolanguage for expressing algorithms in Spanish. This interpreter targets the original version 20220506 and its `<predeterminado>` profile.

[Potoo IDE v0.4.0](https://github.com/diegopn/potoo-ide/releases/tag/v0.4.0) includes this interpreter for `.psc` files. The desktop IDE and this repository’s standalone command-line runner are distributed separately. The commands below are for the standalone runner.

## Original language references

- [PSeInt official website](https://pseint.sourceforge.net/)
- [PSeInt pseudocode reference](https://pseint.sourceforge.net/index.php?page=pseudocodigo.php)
- [PSeInt features and language profiles](https://pseint.sourceforge.net/index.php?page=features.php)
- [Default profile settings](https://sourceforge.net/p/pseint/code/ci/5ee1dc260181191e1cfa83fe02726f6812f6481c/tree/pseint/LangSettings.cpp)
- [Bundled language help for version 20220506](https://sourceforge.net/p/pseint/code/ci/5ee1dc260181191e1cfa83fe02726f6812f6481c/tree/bin/help/)
- [Reference interpreter source](https://sourceforge.net/p/pseint/code/ci/5ee1dc260181191e1cfa83fe02726f6812f6481c/tree/pseint/)

The original source is distributed under [GPL v2](https://sourceforge.net/p/pseint/code/ci/5ee1dc260181191e1cfa83fe02726f6812f6481c/tree/license.txt); this independent implementation has its own license below.

## Compatibility scope and limits

This implementation targets only the original version 20220506 `<predeterminado>` profile; it does not claim compatibility with other configurable profiles. A few host-independent choices are explicit:

- The library counts Unicode scalar values for `Longitud` and `SubCadena`. Precomposed ISO-8859-1 characters therefore occupy one position. Combining sequences and supplementary characters can differ from some original builds; this implementation keeps one Unicode model across host platforms.
- Seeded random draws follow the Linux libc sequence on every host to keep seeded programs reproducible. Results can differ from an original build using another C runtime.
- Parsing and execution stop at 64 active nested levels and return a source diagnostic. This is an implementation safety policy, not a PSeInt language restriction, and can reject deeper programs accepted by the original.

Bytes valid under both encodings are interpreted as UTF-8. The default library host applies the same fallback to input lines; custom hosts provide Unicode strings.

See [reference coverage](REFERENCE-COVERAGE.md) for the selected language profile, tests, and compatibility boundaries.

## Source example

Save a UTF-8 file as `cuenta.psc`:

```text
Algoritmo Cuenta
    Definir limite, contador Como Enteros
    Escribir "Ingrese un límite:"
    Leer limite
    contador <- 1
    Mientras contador <= limite Hacer
        Si contador MOD 2 = 0 Entonces
            Escribir contador, " es par"
        Sino
            Escribir contador, " es impar"
        Fin Si
        contador <- contador + 1
    Fin Mientras
FinAlgoritmo
```

## Development

Use Rust 1.93 or later for local development. Run these commands from the repository root:

```sh
cargo fmt --all -- --check
cargo check --locked
cargo test --locked --all-targets
git diff --check
```

## Standalone command-line runner

Run the sample file from the repository root with:

```sh
cargo run --locked --bin potoo-pseint -- cuenta.psc
```

### Command-line usage

The runner accepts one `.psc` source file and these options:

```text
potoo-pseint [--nouser] [--norun] [--seed=N] [--input=VALUE] [--noinput] <file.psc>
```

- `--nouser` suppresses the CLI's checking, start, and finish messages, leaving program output visible.
- `--norun` checks syntax and types without executing the program.
- `--input=VALUE` supplies one value to the next `Leer`. Repeat the option for additional reads.
- `--noinput` makes execution use only the supplied values instead of waiting on standard input.
- `--seed=N` supplies a repeatable seed for `Azar` and `Aleatorio`. `--seed=-1` uses a time-based seed.
- `--help` prints the usage line. Invalid options and argument counts return status 2; source and runtime errors return a failure status with a file and source location.

Examples:

```sh
potoo-pseint cuenta.psc
potoo-pseint --norun cuenta.psc
potoo-pseint --nouser --input=4 --noinput cuenta.psc
potoo-pseint --nouser --seed=42 cuenta.psc
```

The CLI reads UTF-8 source files and falls back to ISO-8859-1 when the file is not valid UTF-8. Each line read from standard input follows the same rule. Program input and output use the terminal.

## Install a prebuilt runner

The v0.4.0 release provides native CLI packages for Linux x86_64 GNU, Windows x86_64 MSVC, Intel macOS x86_64, and Apple silicon macOS arm64. Download your system's archive and `SHA256SUMS` from the [latest GitHub release](https://github.com/diegopn/potoo-pseint-interpreter/releases/latest), then run the matching commands below from the folder containing both files. Each archive contains `potoo-pseint` (or `potoo-pseint.exe` on Windows) and the repository license. These commands run the `cuenta.psc` example above with an input value of 4.

### Linux x86_64 GNU

```sh
set -euo pipefail
archive="potoo-pseint-interpreter-v0.4.0-x86_64-unknown-linux-gnu.tar.gz"
grep -F "  $archive" SHA256SUMS | sha256sum --check -
tar -xzf "$archive"
mkdir -p "$HOME/.local/bin"
install -m 755 "${archive%.tar.gz}/potoo-pseint" "$HOME/.local/bin/potoo-pseint"
export PATH="$HOME/.local/bin:$PATH"
potoo-pseint --nouser --input=4 --noinput cuenta.psc
```

To keep the command available in new Linux sessions, add the `export PATH="$HOME/.local/bin:$PATH"` line to your shell profile.

### Windows x86_64 MSVC (PowerShell)

```powershell
$archive = "potoo-pseint-interpreter-v0.4.0-x86_64-pc-windows-msvc.zip"
$line = Get-Content .\SHA256SUMS | Where-Object { $_.EndsWith("  $archive") } | Select-Object -First 1
if (-not $line) { throw "No SHA256SUMS entry found for $archive" }
$expected = ($line -split '\s+')[0]
$actual = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant()
if ($actual -ne $expected) { throw "SHA-256 mismatch for $archive" }
$installDir = Join-Path $env:USERPROFILE ".local\bin"
New-Item -ItemType Directory -Force $installDir | Out-Null
Expand-Archive -LiteralPath $archive -DestinationPath $installDir
$exe = Join-Path $installDir "potoo-pseint-interpreter-v0.4.0-x86_64-pc-windows-msvc\potoo-pseint.exe"
& $exe --nouser --input=4 --noinput .\cuenta.psc
```

To run `potoo-pseint.exe` from any folder, add `$env:USERPROFILE\.local\bin\potoo-pseint-interpreter-v0.4.0-x86_64-pc-windows-msvc` to your user `Path` environment variable in Windows Settings.

### Intel macOS x86_64

```sh
set -euo pipefail
archive="potoo-pseint-interpreter-v0.4.0-x86_64-apple-darwin.tar.gz"
grep -F "  $archive" SHA256SUMS | shasum -a 256 -c -
tar -xzf "$archive"
mkdir -p "$HOME/.local/bin"
install -m 755 "${archive%.tar.gz}/potoo-pseint" "$HOME/.local/bin/potoo-pseint"
export PATH="$HOME/.local/bin:$PATH"
potoo-pseint --nouser --input=4 --noinput cuenta.psc
```

### Apple silicon macOS arm64

```sh
set -euo pipefail
archive="potoo-pseint-interpreter-v0.4.0-aarch64-apple-darwin.tar.gz"
grep -F "  $archive" SHA256SUMS | shasum -a 256 -c -
tar -xzf "$archive"
mkdir -p "$HOME/.local/bin"
install -m 755 "${archive%.tar.gz}/potoo-pseint" "$HOME/.local/bin/potoo-pseint"
export PATH="$HOME/.local/bin:$PATH"
potoo-pseint --nouser --input=4 --noinput cuenta.psc
```

On macOS, add the `export PATH="$HOME/.local/bin:$PATH"` line to `~/.zprofile` to keep the command available in future sessions.

## Install from source

Install [Rust and Cargo](https://www.rust-lang.org/tools/install) first. This project requires Rust 1.93 or newer.

```sh
git clone --branch main https://github.com/diegopn/potoo-pseint-interpreter.git
cd potoo-pseint-interpreter
cargo install --path . --locked --bin potoo-pseint
```

Cargo places the executable in its configured binary directory, usually `~/.cargo/bin`. Add that directory to your `PATH` if the `potoo-pseint` command is not found.

To build without installing:

```sh
cargo build --release --locked --bin potoo-pseint
```

The executable is written to `target/release/` (`potoo-pseint.exe` on Windows).

## Use as a Rust library

Use `potoo_pseint_interpreter::check` for source validation or `run` to execute a UTF-8 program with caller-supplied input and output streams. `run_with_host` accepts a `Host` for reading input, clearing the console, waiting, seeding random draws, and receiving execution events. The host can pause or cancel at a source location and inspect local variables or array elements through `Step`. Source diagnostics include one-based line and column positions and preserve the caller locations of runtime errors in subprograms.

Add a local checkout as a path dependency:

```toml
[dependencies]
potoo-pseint-interpreter = { path = "../potoo-pseint-interpreter" }
```

This example checks and runs a program with caller-owned input and output streams:

```rust
use std::io::{self, Cursor};
use potoo_pseint_interpreter::{check, run};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
Algoritmo Suma
    Definir a, b Como Enteros
    Leer a, b
    Escribir a + b
FinAlgoritmo
"#;

    check(source)?;
    let mut input = Cursor::new("2\n3\n");
    let mut output = Vec::new();
    run(source, &mut input, &mut output)?;
    print!("{}", String::from_utf8(output)?);
    Ok(())
}
```

For IDE integration, implement `Host` and call `run_with_host`. The host receives `on_line` callbacks before statements execute; `Step::variable` reads current scalar or array values. Override input, console clearing, waits, random seeding, or execution callbacks to match the embedding environment. The built-in `run` entry point uses the default console host.

During `on_line`, use `step.variables()` to list the current invocation's
variables. Arrays report their dimensions without copying their elements.
For an expanded array, call `step.variable(name, Some(&[row, column]))` with
one-based indices matching its dimensions. An invalid index or unknown name
returns `None`; an uninitialized element has a `None` value. References expose
the current referenced value, and a reference to an element behaves as a
scalar. Inspect only the elements needed for the view. The borrowed `Step`
is valid only inside the callback; retain owned names and values if needed
after it returns. Use the host's callback to pause or cancel execution.

Array keys can also preserve fractional or textual indices, such as `1.5` and
`01`. Use `step.variable_by_key(name, &["1.5"])` to read a stored element by
its exact displayed key. It returns `None` when the key is absent.

## License

This project is licensed under [GPL-3.0-or-later](LICENSE).

## Support

If this interpreter is useful in your work, you can support its continued development:

<p align="left">
  <a href="https://github.com/sponsors/diegopn"><img alt="Become a sponsor" src="https://img.shields.io/badge/Become_a_sponsor-EA4AAA?style=for-the-badge&logo=githubsponsors&logoColor=white"></a>
</p>

## Project policies

- [Code of Conduct](CODE_OF_CONDUCT.md)
- [Contributing](CONTRIBUTING.md)
- [Security Policy](SECURITY.md)

## DOI and citation

No Figshare DOI is assigned for this project. Use the repository's [main branch](https://github.com/diegopn/potoo-pseint-interpreter/tree/main) as the source.

Suggested reference (ABNT NBR 6023:2018):

> NASCIMENTO, Diego Pereira do. *PSeInt Interpreter*. 2026. Programa de computador. Disponível em: https://github.com/diegopn/potoo-pseint-interpreter/tree/main. Acesso em: 3 dez. 2026.

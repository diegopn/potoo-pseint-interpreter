use std::{fs, path::PathBuf, process::Command};

struct TemporaryDirectory(PathBuf);

impl Drop for TemporaryDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn signed_operands_after_binary_operators_require_grouping() {
    let directory = TemporaryDirectory(std::env::temp_dir().join(format!(
        "potoo-pseint-signed-operands-{}",
        std::process::id()
    )));
    fs::create_dir(&directory.0).unwrap();
    let path = directory.0.join("program.psc");
    let run = |source: &str| {
        fs::write(&path, source).unwrap();
        Command::new(env!("CARGO_BIN_EXE_potoo-pseint"))
            .args(["--nouser", "--noinput"])
            .arg(&path)
            .output()
            .unwrap()
    };
    for source in [
        r###"Algoritmo Prueba
Escribir 3 + 2
FinAlgoritmo
"###,
        r###"Algoritmo Prueba
Escribir 3 + (-2)
FinAlgoritmo
"###,
        r###"Algoritmo Prueba
Escribir -2
FinAlgoritmo
"###,
    ] {
        let output = run(source);
        assert!(
            output.status.success(),
            "source {source}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    for expression in ["3 + -2", "3 + +2", "3 - -2", "3 - +2"] {
        let source = r###"Algoritmo Prueba
Escribir __EXPR__
FinAlgoritmo
"###
        .replace("__EXPR__", expression);
        let output = run(&source);
        let diagnostic = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            !output.status.success(),
            "accepted {expression}: {diagnostic}"
        );
        assert!(
            [
                "parenthesize",
                "parênteses",
                "paréntesis",
                "encadrez",
                "parenthétez",
                "store the signed"
            ]
            .iter()
            .any(|message| diagnostic.contains(message)),
            "{expression}: {diagnostic}"
        );
    }
}
